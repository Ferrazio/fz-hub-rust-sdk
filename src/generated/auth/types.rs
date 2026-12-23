//! Tipos do módulo `auth`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::MfaRequiredResponse;
use crate::types::{Nullable, Secret, string_enum, tagged_union};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Body de `POST /v1/auth/login-invite/accept`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcceptBody {
    /// Senha escolhida pela pessoa. Mínimo 8, máximo 1024 (teto contra DoS no hash).
    pub new_password: Secret,
    /// Token do link (64 caracteres hex). Uso único.
    pub token: Secret,
}

impl AcceptBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(new_password: impl Into<Secret>, token: impl Into<Secret>) -> Self {
        Self {
            new_password: new_password.into(),
            token: token.into(),
        }
    }
}

/// Body de `POST /v1/auth/accountant/accept`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantAcceptBody {
    /// Token do link do convite. Uso único.
    pub token: Secret,
}

impl AccountantAcceptBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(token: impl Into<Secret>) -> Self {
        Self {
            token: token.into(),
        }
    }
}

/// Cliente do contador: a empresa que ele atende.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantClientDto {
    /// Aceite do vínculo, instante RFC 3339 UTC.
    pub accepted_at: DateTime<Utc>,
    /// ID do vínculo.
    pub id: String,
    /// Organização do cliente.
    pub organization_id: String,
    /// Nome da organização do cliente.
    pub organization_name: String,
    /// Tenant do cliente.
    pub tenant_id: String,
    /// Nome do tenant do cliente.
    pub tenant_name: String,
}

/// Página de clientes do contador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantClientPageDto {
    /// Os clientes desta página.
    pub items: Vec<AccountantClientDto>,
    /// Cursor opaco da próxima página; `null` na última.
    pub next_page_token: Option<String>,
}

impl crate::Page for AccountantClientPageDto {
    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }
}

impl crate::ItemPage for AccountantClientPageDto {
    type Item = AccountantClientDto;
    fn into_items(self) -> Vec<AccountantClientDto> {
        self.items
    }
}

/// Vínculo de contador da sessão atual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AccountantCurrentDto {
    /// O cliente em que a sessão está; `null` quando a sessão não é de contador
    /// dentro de um cliente.
    pub delegation: Option<AccountantDelegationDto>,
}

/// Cliente em que a sessão do contador está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantDelegationDto {
    /// ID do vínculo.
    pub id: String,
    /// Organização do cliente.
    pub organization_id: String,
    /// Nome da organização do cliente.
    pub organization_name: String,
    /// Tenant do cliente.
    pub tenant_id: String,
    /// Nome do tenant do cliente.
    pub tenant_name: String,
}

/// Troca de sessão do contador. O token anterior já deixou de valer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantSessionSwitchDto {
    /// Organização da sessão nova.
    pub organization_id: String,
    /// Token da sessão nova.
    pub session_token: Secret,
    /// Tenant da sessão nova.
    pub tenant_id: String,
}

/// Resposta de `POST /v1/auth/ingress/complete` quando falta outro fator.
///
/// **Não é falha.** É o caminho para evidência insuficiente: o
/// ingresso continua válido e o usuário segue por outro fator. Recusar na
/// incerteza tranca o usuário legítimo para fora AGORA, e a métrica que dói no
/// login é a FNMR. Nenhum dado de sessão e nenhum cookie saem nesta variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdditionalFactorRequiredResponse {
    /// Sempre `true` nesta variante.
    pub additional_factor_required: bool,
    /// Discriminador da forma: sempre `additional_factor` nesta variante.
    pub step: String,
}

/// Código emitido para o app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppCodeDto {
    /// Código de uso único (256 bits, base62).
    pub code: String,
    /// Segundos de validade do código (60).
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Endereço de volta do app, do registro. O front leva o código para lá.
    pub redirect_uri: String,
}

string_enum! {
    /// O que o app interno troca por token.
    pub enum AppGrantType {
        AuthorizationCode = "authorization_code",
        ClientCredentials = "client_credentials",
    }
}

/// A membership da pessoa na organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppMembershipDto {
    /// Vínculo ativo da pessoa com a organização.
    pub active: bool,
    /// Tem a `permission` pedida (sempre `false` sem `permission`).
    pub has_permission: bool,
    /// Cargo principal; `null` quando não é membro.
    pub role: Option<String>,
    /// Tenant da organização (Snowflake, em string); `null` quando não é membro.
    pub tenant_id: Option<String>,
}

/// Corpo da troca: código (`authorization_code`, o padrão) ou token do
/// próprio sistema (`client_credentials`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppTokenBody {
    /// Id do app no registro (ex.: `fzc_treinamento`; `treinamento` também serve).
    pub client_id: String,
    /// Segredo do app. Só o servidor do app conhece.
    pub client_secret: Secret,
    /// O código recebido no endereço de volta (`authorization_code`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// `authorization_code` (padrão, pede `code`) ou `client_credentials`
    /// (sem pessoa: token com os escopos do sistema, como `docs:read`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub grant_type: Nullable<AppGrantType>,
}

impl AppTokenBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(client_id: impl Into<String>, client_secret: impl Into<Secret>) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            code: None,
            grant_type: Nullable::Absent,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Preenche `grant_type`.
    #[must_use]
    #[inline]
    pub fn grant_type(mut self, grant_type: impl Into<Nullable<AppGrantType>>) -> Self {
        self.grant_type = grant_type.into();
        self
    }
}

/// Sessão nova para o app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppTokenDto {
    /// Token de sessão; vale como `Authorization: Bearer` nas rotas da API.
    pub access_token: Secret,
    /// RFC3339: fim da sessão sem uso.
    pub expires_at: DateTime<Utc>,
    /// Só no `client_credentials`: os escopos do sistema que o token leva.
    pub scopes: Option<Vec<String>>,
}

/// Metadados do servidor de autorização (RFC 8414).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizationServerMetadataDto {
    /// Onde começa a autorização.
    pub authorization_endpoint: String,
    /// `iss` volta no redirecionamento (RFC 9207).
    pub authorization_response_iss_parameter_supported: bool,
    /// `client_id` pode ser a URL de um documento de metadados (CIMD).
    pub client_id_metadata_document_supported: bool,
    /// Sempre `S256`.
    pub code_challenge_methods_supported: Vec<String>,
    /// `authorization_code` e `refresh_token`.
    pub grant_types_supported: Vec<String>,
    /// Introspecção (RFC 7662), só para app interno.
    pub introspection_endpoint: String,
    /// `https://gate.ferrazio.com`.
    pub issuer: String,
    /// Registro dinâmico (RFC 7591), fallback do CIMD.
    pub registration_endpoint: String,
    /// Sempre `code`.
    pub response_types_supported: Vec<String>,
    /// Revogação (RFC 7009).
    pub revocation_endpoint: String,
    /// Escopos.
    pub scopes_supported: Vec<String>,
    /// Onde o código e o refresh viram token.
    pub token_endpoint: String,
    /// Cliente público: `none`.
    pub token_endpoint_auth_methods_supported: Vec<String>,
}

/// Um app autorizado, como a central de integrações mostra. Sem segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizedAppDto {
    /// `false`: desligado no registro; a emissão responde `404`.
    pub active: bool,
    /// Id do app no registro (ex.: `fzc_treinamento`; `treinamento` também serve).
    pub id: String,
    /// RFC3339 do último código emitido para a organização da sessão, ou
    /// `null` se nunca.
    pub last_authorized_at: Option<DateTime<Utc>>,
    /// Nome legível (ex.: "Central de Treinamento").
    pub name: String,
    /// Origem do endereço de volta (ex.: `https://training.ferrazio.com`).
    pub redirect_origin: String,
}

/// Envelope da listagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizedAppListDto {
    /// Os apps do registro, ordenados pelo id.
    pub items: Vec<AuthorizedAppDto>,
}

/// Configuração pública da tela de entrar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamEntryConfigDto {
    /// Templates que o tenant pode usar.
    pub allowed_templates: Vec<String>,
    /// Favicon do tema ativo. `null` quando não traz.
    pub favicon: Option<String>,
    /// `password`, `passkey` e `sso`, os que valem para o tenant.
    pub login_methods: Vec<String>,
    /// Logos do tema ativo.
    pub logo: IamEntryLogoDto,
    /// Nome da marca do tema ativo, ou o nome do tenant.
    pub name: String,
    /// IdPs ligados.
    pub sso_providers: Vec<IamEntrySsoProviderDto>,
    /// Tenant (Snowflake, em string).
    pub tenant_id: String,
    /// Tema ativo. `null`: o tenant não tem tema ativo.
    pub theme: Option<IamEntryThemeDto>,
}

/// Logos da tela de entrar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct IamEntryLogoDto {
    /// Logo para fundo escuro. `null` quando o tema ativo não traz.
    pub dark: Option<String>,
    /// Logo para fundo claro. `null` quando o tema ativo não traz.
    pub light: Option<String>,
}

/// Um IdP ligado, como o botão da tela de entrar o mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamEntrySsoProviderDto {
    /// Texto do botão.
    pub display_name: String,
    /// `oidc:<id>`, o valor que o início do SSO recebe.
    pub provider: String,
}

/// O tema ativo como a tela de entrar o vê: sem nome nem datas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamEntryThemeDto {
    /// `th_` + 12 caracteres `[a-z0-9]`.
    pub id: String,
    /// Template do catálogo.
    pub layout: String,
    /// Textos da tela de entrar na língua padrão.
    pub messages: Value,
    /// `{light?, dark?, radius?, font?}`.
    pub tokens: Value,
    /// Os mesmos textos por língua.
    pub translations: Value,
}

/// Tenant dono do domínio de login.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamLoginDomainDto {
    /// Domínio normalizado que casou.
    pub domain: String,
    /// Tenant dono do domínio (Snowflake, em string).
    pub tenant_id: String,
    /// Nome do tenant, para a tela de login.
    pub tenant_name: String,
}

/// Request body for `POST /v1/auth/ingress/challenge` and
/// `POST /v1/auth/ingress/complete`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IngressBody {
    /// Opaque ingress token received in the login response.
    pub ingress_token: Secret,
}

impl IngressBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ingress_token: impl Into<Secret>) -> Self {
        Self {
            ingress_token: ingress_token.into(),
        }
    }
}

/// Response body for `POST /v1/auth/ingress/challenge`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IngressChallengeResponse {
    /// Seconds until the challenge expires.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Single-use value binding the captured media to this issuance. Must be
    /// echoed back with the capture.
    pub nonce: String,
    /// Movements to perform, **in order**: `turn_left`, `turn_right`, `look_up`,
    /// `look_down`, `move_closer`. The sequence is drawn by the server on every
    /// issuance - a predictable one is defeated by a video recorded once.
    pub steps: Vec<LivenessStep>,
}

tagged_union! {
    /// As duas formas do `200` de `POST /v1/auth/ingress/complete`.
    pub enum IngressCompleteResponse by "step" {
        Session(IngressSessionResponse) = "session",
        AdditionalFactor(AdditionalFactorRequiredResponse) = "additional_factor",
    }
}

/// Resposta de `POST /v1/auth/ingress/complete` quando a sessão plena é emitida.
///
/// O portão de ingresso roda depois do login e antes de ver o app;
/// vencido o portão, a resposta é uma sessão como qualquer outra, mais o
/// discriminador `additional_factor_required`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IngressSessionResponse {
    /// Sempre `false` nesta variante: discrimina da
    /// `AdditionalFactorRequiredResponse`.
    pub additional_factor_required: bool,
    /// TTL restante da sessão, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Discriminador da forma: sempre `session` nesta variante.
    pub step: String,
    /// Snowflake do tenant do usuário, em texto decimal.
    pub tenant_id: String,
    /// Token opaco de sessão (base64url, 44 chars).
    pub token: Secret,
    /// Snowflake do usuário autenticado, em texto decimal.
    pub user_id: String,
}

string_enum! {
    /// One movement of the liveness challenge. Spec only: the wire
    /// carries the text the service drew, and this enum documents the closed set.
    pub enum LivenessStep {
        TurnLeft = "turn_left",
        TurnRight = "turn_right",
        LookUp = "look_up",
        LookDown = "look_down",
        MoveCloser = "move_closer",
    }
}

/// Request body for `POST /v1/auth/login`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginBody {
    /// Unique identifier for the user. Typically an e-mail address, but the exact format
    /// is determined by the tenant configuration in `iam`. Max 255 chars. Required.
    pub identifier: String,
    /// Campo `password`.
    pub password: Secret,
}

impl LoginBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(identifier: impl Into<String>, password: impl Into<Secret>) -> Self {
        Self {
            identifier: identifier.into(),
            password: password.into(),
        }
    }
}

/// Resposta de login bem-sucedido quando MFA não é exigido ou já está satisfeito.
///
/// O `token` deve ser enviado em todas as requisições autenticadas subsequentes
/// como `Authorization: Bearer <token>`. Armazenar de forma segura - é equivalente
/// a uma senha enquanto vigente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginOkResponse {
    /// TTL restante da sessão em segundos a partir do momento da resposta.
    /// Clientes podem usar para exibir aviso de expiração sem fazer polling.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Sempre `false` nesta variante - discrimina da `MfaRequiredResponse`.
    /// Clientes devem verificar este campo antes de usar o token.
    pub mfa_required: bool,
    /// `true` quando o usuário tem MFA/OTP ativo na conta (já satisfeito neste
    /// login direto). Mapeado de `LoginResponse.otp_required`. Permite ao cliente
    /// exibir indicadores de "conta protegida por 2FA" sem chamada adicional.
    pub otp_required: bool,
    /// Discriminador da forma: sempre `session` nesta variante.
    pub step: String,
    /// Snowflake do tenant ao qual o usuário pertence, em texto decimal.
    pub tenant_id: String,
    /// Campo `token`.
    pub token: Secret,
    /// Snowflake do usuário autenticado, em texto decimal: passa de 2^53 e um
    /// número JSON arredondaria para outro id.
    pub user_id: String,
}

tagged_union! {
    /// As quatro formas do `200` de `POST /v1/auth/login`. Declarar só a variante de sessão,
    /// como a spec fazia até 04/09/2026, fazia o cliente gerado quebrar
    /// exatamente no caminho de MFA.
    pub enum LoginResponse by "step" {
        Session(LoginOkResponse) = "session",
        Mfa(MfaRequiredResponse) = "mfa",
        TenantChoice(TenantChoiceRequiredResponse) = "tenant_choice",
        Verification(LoginVerificationRequiredResponse) = "verification",
    }
}

/// Corpo de `POST /v1/auth/login/tenant`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginTenantBody {
    /// Token de uso único (5 minutos) devolvido pelo login com
    /// `tenant_choice_required: true`.
    pub choice_token: Secret,
    /// Snowflake do tenant escolhido, um dos `tenants` da resposta do login.
    pub tenant_id: String,
}

impl LoginTenantBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(choice_token: impl Into<Secret>, tenant_id: impl Into<String>) -> Self {
        Self {
            choice_token: choice_token.into(),
            tenant_id: tenant_id.into(),
        }
    }
}

/// Uma das empresas onde a senha conferiu na entrada pelo hub.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginTenantOptionDto {
    /// Domínio primário quando o tenant só deixa entrar por ele; `null`
    /// quando a sessão pode abrir pelo hub.
    pub login_host: Option<String>,
    /// Nome de exibição do tenant.
    pub name: String,
    /// Snowflake do tenant em texto decimal.
    pub tenant_id: String,
}

/// Um contato da conta, mascarado, na verificação de entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginVerificationChannelDto {
    /// `whatsapp` ou `email`.
    pub channel: LoginVerificationChannelKind,
    /// Contato mascarado para a pessoa reconhecer.
    pub masked: String,
}

string_enum! {
    /// Canal da verificação de entrada: só documenta os valores, o fio é texto.
    pub enum LoginVerificationChannelKind {
        Whatsapp = "whatsapp",
        Email = "email",
    }
}

/// Resposta do login quando a entrada foge do padrão da conta (aparelho,
/// país ou região nunca vistos).
///
/// Nenhuma sessão nem cookie saem. O cliente mostra `channels`, a pessoa
/// escolhe um e digita o contato inteiro em
/// `POST /v1/auth/login/verification/send`, e depois o código em
/// `POST /v1/auth/login/verification/verify`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginVerificationRequiredResponse {
    /// WhatsApp primeiro, depois e-mail.
    pub channels: Vec<LoginVerificationChannelDto>,
    /// Sempre `false` nesta variante.
    pub mfa_required: bool,
    /// Discriminador da forma: sempre `verification` nesta variante.
    pub step: String,
    /// Sempre `true` nesta variante: discrimina das demais.
    pub verification_required: bool,
    /// Uso único, 15 minutos.
    pub verification_token: Secret,
}

/// Corpo de `POST /v1/auth/login/verification/send`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginVerificationSendBody {
    /// `whatsapp` ou `email`, um dos `channels` da resposta do login.
    pub channel: String,
    /// O contato inteiro, digitado pela pessoa: precisa bater com o da conta.
    pub contact: String,
    /// Token de uso único devolvido pelo login com `step: "verification"`.
    pub verification_token: Secret,
}

impl LoginVerificationSendBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        channel: impl Into<String>,
        contact: impl Into<String>,
        verification_token: impl Into<Secret>,
    ) -> Self {
        Self {
            channel: channel.into(),
            contact: contact.into(),
            verification_token: verification_token.into(),
        }
    }
}

/// Resposta de `POST /v1/auth/login/verification/send`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginVerificationSentResponse {
    /// Validade do código, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
}

/// Corpo de `POST /v1/auth/login/verification/verify`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginVerificationVerifyBody {
    /// Código de 6 dígitos recebido no canal escolhido.
    pub code: String,
    /// O mesmo token usado no envio.
    pub verification_token: Secret,
}

impl LoginVerificationVerifyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, verification_token: impl Into<Secret>) -> Self {
        Self {
            code: code.into(),
            verification_token: verification_token.into(),
        }
    }
}

/// O pedido de autorização, para a tela de consentimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpAuthorizationRequestDto {
    /// O cliente MCP.
    pub client_id: String,
    /// Nome do cliente.
    pub client_name: String,
    /// Expiração do pedido (RFC 3339, UTC).
    pub expires_at: DateTime<Utc>,
    /// Organizações ativas da pessoa.
    pub organizations: Vec<McpConsentOrganizationDto>,
    /// Para onde a decisão volta.
    pub redirect_uri: String,
    /// Id do pedido.
    pub request_id: String,
    /// O recurso protegido.
    pub resource: String,
    /// Escopos pedidos.
    pub scopes: Vec<String>,
}

string_enum! {
    /// O tipo do token emitido (RFC 6750).
    pub enum McpBearerType {
        Bearer = "Bearer",
    }
}

/// Uma conexão de IA da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpConnectionDto {
    /// O cliente MCP.
    pub client_id: String,
    /// Nome do cliente.
    pub client_name: String,
    /// Criação (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Id da conexão.
    pub id: String,
    /// Último uso (RFC 3339, UTC); `null` = nunca.
    pub last_used_at: Option<DateTime<Utc>>,
    /// O servidor a que a conexão dá acesso (a documentação ou a plataforma).
    pub resource: String,
    /// Escopos.
    pub scopes: Vec<String>,
    /// Quem consentiu (Snowflake, em string).
    pub user_id: String,
    /// Nome de quem consentiu.
    pub user_name: String,
}

/// Envelope da listagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpConnectionListDto {
    /// As conexões vivas, da mais recente para a mais antiga.
    pub items: Vec<McpConnectionDto>,
}

/// A decisão da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpConsentBody {
    /// `allow` ou `deny`.
    pub decision: String,
    /// Organização escolhida (Snowflake, em string). Obrigatória no `allow`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Id do pedido.
    pub request_id: String,
}

impl McpConsentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(decision: impl Into<String>, request_id: impl Into<String>) -> Self {
        Self {
            decision: decision.into(),
            request_id: request_id.into(),
            organization_id: None,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<String>) -> Self {
        self.organization_id = Some(organization_id.into());
        self
    }
}

/// Para onde a tela manda a pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpConsentDto {
    /// O `redirect_uri` com `code`, `state` e `iss`, ou com `error=access_denied`.
    pub redirect_to: String,
}

/// Uma organização em que a pessoa pode (ou não) consentir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpConsentOrganizationDto {
    /// Tem `ia.documentacao.conectar` nela.
    pub can_consent: bool,
    /// Nome da organização.
    pub name: String,
    /// Snowflake, em string.
    pub organization_id: String,
}

string_enum! {
    /// O que a troca do cliente MCP pede.
    pub enum McpGrantType {
        AuthorizationCode = "authorization_code",
        RefreshToken = "refresh_token",
    }
}

/// Corpo da introspecção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct McpIntrospectForm {
    /// O `fzoa_` a conferir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<Secret>,
    /// Dica, ignorada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub token_type_hint: Nullable<String>,
}

impl McpIntrospectForm {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            token: None,
            token_type_hint: Nullable::Absent,
        }
    }

    /// Preenche `token`.
    #[must_use]
    #[inline]
    pub fn token(mut self, token: impl Into<Secret>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Preenche `token_type_hint`.
    #[must_use]
    #[inline]
    pub fn token_type_hint(mut self, token_type_hint: impl Into<Nullable<String>>) -> Self {
        self.token_type_hint = token_type_hint.into();
        self
    }
}

string_enum! {
    /// De quem é o token conferido.
    pub enum McpIntrospectedTokenType {
        Oauth = "oauth",
        App = "app",
    }
}

/// Resultado da introspecção (RFC 7662). Inativo = só `{"active": false}`.
/// Token de app interno (`fzat_`): `sub` e `organization_id` vêm `null` e
/// `aud` não vem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpIntrospectionDto {
    /// Token vivo (e, no `oauth`, conexão não revogada e a pessoa ainda
    /// membro com a permissão).
    pub active: bool,
    /// O `resource` do pedido; ausente no token de app.
    pub aud: Option<String>,
    /// O cliente (MCP ou app interno).
    pub client_id: Option<String>,
    /// Expiração (epoch, segundos).
    #[serde(default, with = "crate::wire::exact")]
    pub exp: Option<i64>,
    /// Organização escolhida no consentimento; `null` no token de app.
    pub organization_id: Option<String>,
    /// Escopos, separados por espaço.
    pub scope: Option<String>,
    /// Usuário (Snowflake, em string); `null` no token de app.
    pub sub: Option<String>,
    /// `oauth` (cliente MCP, `fzoa_`) ou `app` (app interno, `fzat_`).
    pub token_type: Option<McpIntrospectedTokenType>,
}

/// Pedido de registro dinâmico (fallback de quem não publica CIMD).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct McpRegisterBody {
    /// Nome mostrado na tela de consentimento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// Ignorado: sempre `authorization_code` e `refresh_token`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub grant_types: Nullable<Vec<String>>,
    /// De 1 a 10 endereços de volta (https, ou http só em loopback).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_uris: Option<Vec<String>>,
    /// Ignorado: sempre `code`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub response_types: Nullable<Vec<String>>,
    /// Ignorado: o escopo vem no pedido de autorização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<String>,
    /// Ignorado: sempre `none` (cliente público, PKCE).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub token_endpoint_auth_method: Nullable<String>,
}

impl McpRegisterBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            client_name: None,
            grant_types: Nullable::Absent,
            redirect_uris: None,
            response_types: Nullable::Absent,
            scope: Nullable::Absent,
            token_endpoint_auth_method: Nullable::Absent,
        }
    }

    /// Preenche `client_name`.
    #[must_use]
    #[inline]
    pub fn client_name(mut self, client_name: impl Into<String>) -> Self {
        self.client_name = Some(client_name.into());
        self
    }

    /// Preenche `grant_types`.
    #[must_use]
    #[inline]
    pub fn grant_types(mut self, grant_types: impl Into<Nullable<Vec<String>>>) -> Self {
        self.grant_types = grant_types.into();
        self
    }

    /// Preenche `redirect_uris`.
    #[must_use]
    #[inline]
    pub fn redirect_uris(
        mut self,
        redirect_uris: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.redirect_uris = Some(redirect_uris.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `response_types`.
    #[must_use]
    #[inline]
    pub fn response_types(mut self, response_types: impl Into<Nullable<Vec<String>>>) -> Self {
        self.response_types = response_types.into();
        self
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<String>>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Preenche `token_endpoint_auth_method`.
    #[must_use]
    #[inline]
    pub fn token_endpoint_auth_method(
        mut self,
        token_endpoint_auth_method: impl Into<Nullable<String>>,
    ) -> Self {
        self.token_endpoint_auth_method = token_endpoint_auth_method.into();
        self
    }
}

/// Cliente registrado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpRegisteredClientDto {
    /// `fzdc_...`.
    pub client_id: String,
    /// O nome.
    pub client_name: String,
    /// `authorization_code` e `refresh_token`.
    pub grant_types: Vec<String>,
    /// Os endereços de volta.
    pub redirect_uris: Vec<String>,
    /// `code`.
    pub response_types: Vec<String>,
    /// Sempre `none`.
    pub token_endpoint_auth_method: String,
}

/// Corpo do `/oauth/revoke` (RFC 7009).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct McpRevokeForm {
    /// Ignorado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub client_id: Nullable<String>,
    /// O `fzoa_` ou o `fzor_`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<Secret>,
    /// Dica, ignorada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub token_type_hint: Nullable<String>,
}

impl McpRevokeForm {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            client_id: Nullable::Absent,
            token: None,
            token_type_hint: Nullable::Absent,
        }
    }

    /// Preenche `client_id`.
    #[must_use]
    #[inline]
    pub fn client_id(mut self, client_id: impl Into<Nullable<String>>) -> Self {
        self.client_id = client_id.into();
        self
    }

    /// Preenche `token`.
    #[must_use]
    #[inline]
    pub fn token(mut self, token: impl Into<Secret>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Preenche `token_type_hint`.
    #[must_use]
    #[inline]
    pub fn token_type_hint(mut self, token_type_hint: impl Into<Nullable<String>>) -> Self {
        self.token_type_hint = token_type_hint.into();
        self
    }
}

/// Tokens emitidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpTokenDto {
    /// `fzoa_...`, vale `expires_in` segundos (1 hora).
    pub access_token: Secret,
    /// Segundos de validade.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// `fzor_...`: cada uso devolve outro; reusar o antigo revoga a conexão.
    pub refresh_token: Secret,
    /// Escopos concedidos, separados por espaço.
    pub scope: String,
    /// Sempre `Bearer`.
    pub token_type: McpBearerType,
}

/// Corpo do `/oauth/token` (form, RFC 6749 §4.1.3 e §6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct McpTokenForm {
    /// O mesmo do pedido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// O código (60 s, uso único).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// PKCE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_verifier: Option<String>,
    /// `authorization_code` ou `refresh_token`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_type: Option<McpGrantType>,
    /// O mesmo do pedido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
    /// `fzor_...`, rotativo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<Secret>,
    /// O mesmo `resource` do pedido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
}

impl McpTokenForm {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            client_id: None,
            code: None,
            code_verifier: None,
            grant_type: None,
            redirect_uri: None,
            refresh_token: None,
            resource: None,
        }
    }

    /// Preenche `client_id`.
    #[must_use]
    #[inline]
    pub fn client_id(mut self, client_id: impl Into<String>) -> Self {
        self.client_id = Some(client_id.into());
        self
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Preenche `code_verifier`.
    #[must_use]
    #[inline]
    pub fn code_verifier(mut self, code_verifier: impl Into<String>) -> Self {
        self.code_verifier = Some(code_verifier.into());
        self
    }

    /// Preenche `grant_type`.
    #[must_use]
    #[inline]
    pub fn grant_type(mut self, grant_type: McpGrantType) -> Self {
        self.grant_type = Some(grant_type);
        self
    }

    /// Preenche `redirect_uri`.
    #[must_use]
    #[inline]
    pub fn redirect_uri(mut self, redirect_uri: impl Into<String>) -> Self {
        self.redirect_uri = Some(redirect_uri.into());
        self
    }

    /// Preenche `refresh_token`.
    #[must_use]
    #[inline]
    pub fn refresh_token(mut self, refresh_token: impl Into<Secret>) -> Self {
        self.refresh_token = Some(refresh_token.into());
        self
    }

    /// Preenche `resource`.
    #[must_use]
    #[inline]
    pub fn resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }
}

/// Resposta de `GET /auth/me` - retorna o contexto completo da sessão autenticada.
///
/// Útil para o cliente sincronizar seu estado local após login, verificar qual
/// tenant/organização está ativa e confirmar se MFA está satisfeito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeResponse {
    /// Snowflake do membro (vínculo usuário-organização) na sessão, em texto
    /// decimal. `null` quando `organization_id` é `null` ou o modelo de membro
    /// não se aplica.
    pub member_id: Option<String>,
    /// `true` se o usuário completou verificação MFA nesta sessão.
    /// Operações sensíveis (ex: transferências, mudança de senha) podem exigir
    /// `mfa_passed = true` como pré-condição.
    pub mfa_passed: bool,
    /// Snowflake da organização ativa na sessão, em texto decimal.
    /// `null` quando o usuário não selecionou organização ou o tenant não usa orgs.
    pub organization_id: Option<String>,
    /// `true` quando a equipe da Ferrazio atende por esta sessão.
    pub support_access: bool,
    /// Snowflake do tenant ao qual o usuário pertence, em texto decimal.
    /// Todas as queries de dados são isoladas por este valor.
    pub tenant_id: String,
    /// Nome do tenant da sessão (vazio quando o `iam` não respondeu).
    ///
    /// É o único lugar em que o cliente recebe esse nome: a gestão de tenants
    /// é superfície de operador. Sem ele, a interface não tem como dizer em que
    /// empresa a pessoa está.
    pub tenant_name: String,
    /// Snowflake do usuário autenticado, em texto decimal: passa de 2^53 e um
    /// número JSON arredondaria para outro id.
    pub user_id: String,
}

/// Body de `POST /v1/auth/login-alert/not-me`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NotMeBody {
    /// O `t` do link do aviso de entrada. Uso único.
    pub token: Secret,
}

impl NotMeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(token: impl Into<Secret>) -> Self {
        Self {
            token: token.into(),
        }
    }
}

/// Request body for `POST /v1/auth/password-reset/confirm`.
///
/// Carries the single-use reset token (delivered by email) and the desired new password.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PasswordResetConfirmBody {
    /// New plaintext password, transmitted exclusively over HTTPS/TLS. Minimum 8 chars
    /// to enforce a basic length policy; maximum 1 024 chars to prevent DoS via the
    /// hashing routine.
    pub new_password: Secret,
    /// Single-use recovery code authorizing MFA removal. Empty string when
    /// `remove_mfa` is `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_code: Option<Secret>,
    /// When `true`, the reset also disables MFA on the account - used when the user
    /// lost access to their authenticator. Defaults to `false` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_mfa: Option<bool>,
    /// Single-use reset token received in the password-reset email. Typically 64 hex
    /// characters (32 random bytes). Validated and consumed atomically by `auth` -
    /// a second use of the same token returns `401`.
    pub token: Secret,
}

impl PasswordResetConfirmBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(new_password: impl Into<Secret>, token: impl Into<Secret>) -> Self {
        Self {
            new_password: new_password.into(),
            token: token.into(),
            recovery_code: None,
            remove_mfa: None,
        }
    }

    /// Preenche `recovery_code`.
    #[must_use]
    #[inline]
    pub fn recovery_code(mut self, recovery_code: impl Into<Secret>) -> Self {
        self.recovery_code = Some(recovery_code.into());
        self
    }

    /// Preenche `remove_mfa`.
    #[must_use]
    #[inline]
    pub fn remove_mfa(mut self, remove_mfa: bool) -> Self {
        self.remove_mfa = Some(remove_mfa);
        self
    }
}

/// Request body for `POST /v1/auth/password-reset/request`.
///
///  Phase 3: `tenant_id` was removed. The tenant context is now derived
/// internally by `iam` from the email address - clients never need to supply it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PasswordResetRequestBody {
    /// Email address of the user requesting the reset.
    pub email: String,
}

impl PasswordResetRequestBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
        }
    }
}

/// A aprovação de um plano da I.A.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlanProofBody {
    /// Código de 6 dígitos do aplicativo autenticador. Sem ele, a prova vale
    /// só para os passos que pedem aprovação (nível 3).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<Secret>,
    /// Hash do plano mostrado à pessoa (SHA-256 em hexadecimal).
    pub plan_hash: String,
    /// Id do plano (Snowflake em texto).
    pub plan_id: String,
    /// Números dos passos aprovados. Sem a lista, valem todos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub steps: Nullable<Vec<i32>>,
}

impl PlanProofBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(plan_hash: impl Into<String>, plan_id: impl Into<String>) -> Self {
        Self {
            plan_hash: plan_hash.into(),
            plan_id: plan_id.into(),
            code: Nullable::Absent,
            steps: Nullable::Absent,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<Secret>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `steps`.
    #[must_use]
    #[inline]
    pub fn steps(mut self, steps: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.steps = steps.into();
        self
    }
}

/// Prova do plano. Vai no cabeçalho `x-fz-plan-proof` das chamadas do plano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlanProofDto {
    /// Quando deixa de valer (RFC 3339).
    pub expires_at: DateTime<Utc>,
    /// Prova opaca. Cobre cada passo aprovado deste plano, uma vez cada um.
    pub proof: String,
}

/// Resultado da descoberta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SsoDiscoverDto {
    /// IdPs que atendem o e-mail. Vazio quando nenhum (a tela segue com senha).
    pub items: Vec<SsoDiscoveredIdpDto>,
}

/// IdP oferecido na tela de entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SsoDiscoveredIdpDto {
    /// Nome no botão.
    pub display_name: String,
    /// Valor de `provider` para `POST /v1/auth/oauth/initiate`.
    pub provider: String,
    /// Tenant dono do IdP, para o `tenant_id` do initiate.
    pub tenant_id: String,
}

/// Resposta da entrada pelo hub quando falta escolher a empresa.
///
/// A senha conferiu em mais de um tenant, ou o único só deixa entrar pelo
/// próprio domínio. Nenhuma sessão nem cookie saem: o cliente mostra
/// `tenants` e segue em `POST /v1/auth/login/tenant` com `choice_token`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TenantChoiceRequiredResponse {
    /// Uso único, 5 minutos.
    pub choice_token: Secret,
    /// Sempre `false` nesta variante.
    pub mfa_required: bool,
    /// Discriminador da forma: sempre `tenant_choice` nesta variante.
    pub step: String,
    /// Sempre `true` nesta variante: discrimina das demais.
    pub tenant_choice_required: bool,
    /// No máximo 10, na ordem em que o login achou as contas.
    pub tenants: Vec<LoginTenantOptionDto>,
}
