//! Rotas do módulo `auth`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AcceptBody, AccountantAcceptBody, AccountantClientDto, AccountantCurrentDto,
    AccountantSessionSwitchDto, AppCodeDto, AppTokenBody, AppTokenDto,
    AuthorizationServerMetadataDto, AuthorizedAppListDto, IamLoginDomainDto, IngressBody,
    IngressChallengeResponse, IngressCompleteResponse, LoginBody, LoginResponse, LoginTenantBody,
    LoginVerificationSendBody, LoginVerificationSentResponse, LoginVerificationVerifyBody,
    McpAuthorizationRequestDto, McpConnectionListDto, McpConsentBody, McpConsentDto,
    McpIntrospectForm, McpIntrospectionDto, McpRegisterBody, McpRegisteredClientDto, McpRevokeForm,
    McpTokenDto, McpTokenForm, MeResponse, NotMeBody, PasswordResetConfirmBody,
    PasswordResetRequestBody, PlanProofBody, PlanProofDto,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `auth`. Acesso: `fz.auth()`.
#[derive(Debug, Clone)]
pub struct Auth(pub(crate) Ferrazio);

impl Auth {
    /// Aceita o convite de contador.
    ///
    /// Exige a sessão do escritório do contador, em outra empresa. Sessão de chave
    /// de API ou sessão dentro de um cliente não aceitam.
    ///
    /// Rota: `POST /v1/auth/accountant/accept`
    #[inline]
    pub fn accept_accountant_invite(
        &self,
        body: &AccountantAcceptBody,
    ) -> Call<AccountantClientDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/accountant/accept", &[]);
        call.set_json(body);
        call
    }

    /// Cria a senha a partir do link do convite.
    ///
    /// Rota pública: a pessoa convidada ainda não tem login. O token é de uso único;
    /// com ele consumido, a senha fica gravada e o login passa a valer. Link
    /// inválido, expirado ou já usado responde `401`, sem distinguir os casos.
    ///
    /// Rota: `POST /v1/auth/login-invite/accept` (pública)
    #[inline]
    pub fn accept_login_invite(&self, body: &AcceptBody) -> Call<()> {
        let mut call =
            Call::empty(&self.0, Method::POST, "/v1/auth/login-invite/accept", &[]).public();
        call.set_json(body);
        call
    }

    /// Início da autorização (OAuth 2.1, PKCE S256 obrigatório).
    ///
    /// Confere o cliente (CIMD ou registro), o `redirect_uri` exato, os escopos,
    /// o PKCE e o `resource`, guarda o pedido por 10 minutos e manda a pessoa
    /// para `https://hub.ferrazio.com/autorizar/ia?req=<id>`.
    ///
    /// Rota: `GET /oauth/authorize` (pública)
    #[inline]
    pub fn authorize(&self) -> ops::Authorize {
        ops::Authorize(Call::raw(&self.0, Method::GET, "/oauth/authorize", &[]).public())
    }

    /// Decide o pedido de autorização: concede na organização escolhida ou recusa.
    ///
    /// `allow` exige `organization_id` com `ia.documentacao.conectar` e devolve o
    /// `redirect_uri` com `code`, `state` e `iss`; `deny` devolve com
    /// `error=access_denied`. O pedido só pode ser decidido uma vez.
    ///
    /// Rota: `POST /v1/auth/oauth/consent`
    #[inline]
    pub fn consent(&self, body: &McpConsentBody) -> Call<McpConsentDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/oauth/consent", &[]);
        call.set_json(body);
        call
    }

    /// Diz se a sessão é de contador dentro de um cliente.
    ///
    /// O front usa para mostrar a faixa de "voltar ao escritório".
    ///
    /// Rota: `GET /v1/auth/accountant/current`
    #[inline]
    pub fn current(&self) -> Call<AccountantCurrentDto> {
        Call::json(&self.0, Method::GET, "/v1/auth/accountant/current", &[])
    }

    /// `GET /v1/auth/sso/discover` - IdPs que atendem o e-mail.
    ///
    /// Só oferece IdP ligado cujo domínio de e-mail é domínio próprio provado do
    /// tenant dono. Na entrada pelo domínio próprio (escopo de login assinado), os
    /// IdPs ligados daquele tenant, com ou sem e-mail; no hub, pelo domínio do
    /// e-mail e só quando um único tenant o atende (sem e-mail, lista vazia).
    ///
    /// Rota: `GET /v1/auth/sso/discover` (pública)
    #[inline]
    pub fn discover(&self) -> ops::Discover {
        ops::Discover(Call::json(&self.0, Method::GET, "/v1/auth/sso/discover", &[]).public())
    }

    /// Entra no cliente.
    ///
    /// Troca a sessão do escritório por uma sessão no cliente, com o MFA já
    /// cumprido e o mesmo prazo de vida. O token anterior deixa de valer.
    ///
    /// - `link_id`: ID do vínculo
    ///
    /// Rota: `POST /v1/auth/accountant/clients/{link_id}/enter`
    #[inline]
    pub fn enter_client(&self, link_id: &str) -> Call<AccountantSessionSwitchDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/auth/accountant/clients/{link_id}/enter",
            &[&link_id],
        )
    }

    /// `GET /v1/auth/entry-config` - o que a tela de entrar precisa antes da
    /// sessão.
    ///
    /// Nunca expõe issuer, client id, domínios do IdP nem outro tema além do
    /// ativo, e não traz `organization`: antes da sessão não há organização. Com
    /// `host`, a regra é a de `/v1/auth/login-domain`: sem a chave de serviço do
    /// canal o `404` é o mesmo de host desconhecido.
    ///
    /// Rota: `GET /v1/auth/entry-config` (pública)
    #[inline]
    pub fn entry_config(&self) -> ops::EntryConfig {
        ops::EntryConfig(Call::json(&self.0, Method::GET, "/v1/auth/entry-config", &[]).public())
    }

    /// Troca o código (ou as credenciais do app) por um token.
    ///
    /// `authorization_code` (padrão): o servidor do app troca o código por uma
    /// sessão nova do mesmo usuário, revogável e visível em `/v1/auth/sessions`.
    /// `client_credentials`: o app recebe um token `fzat_` do próprio sistema,
    /// sem pessoa, com os escopos do registro (como `docs:read`, que lê o
    /// `openapi.json`). Qualquer recusa é `400 {"error":"invalid_grant"}`.
    ///
    /// Rota: `POST /v1/auth/apps/token` (pública)
    #[inline]
    pub fn exchange_token(&self, body: &AppTokenBody) -> Call<AppTokenDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/apps/token", &[]).public();
        call.set_json(body);
        call
    }

    /// Lê o pedido de autorização para a tela de consentimento.
    ///
    /// O Hub mostra o cliente, os escopos e as organizações da pessoa, cada uma
    /// dizendo se ela pode consentir (`ia.documentacao.conectar`).
    ///
    /// - `id`: Id do pedido (`req` da tela)
    ///
    /// Rota: `GET /v1/auth/oauth/requests/{id}`
    #[inline]
    pub fn get_request(&self, id: &str) -> Call<McpAuthorizationRequestDto> {
        Call::json(&self.0, Method::GET, "/v1/auth/oauth/requests/{id}", &[&id])
    }

    /// `POST /v1/auth/ingress/challenge` - public route; issues the liveness challenge.
    ///
    /// # Why this route is public
    ///
    /// It is authenticated by the ingress token in the body, not by a session - a
    /// user standing at the ingress gate does not have a session yet, and that is
    /// precisely what the gate means. Putting it behind `authenticate` would make
    /// the gate unreachable.
    ///
    /// # Why a browser needs a challenge at all
    ///
    /// Face ID projects ~30k infrared points and reads real relief, so a printed
    /// photo dies at the sensor. A browser gives one monocular RGB camera and no
    /// depth map. Here depth comes from **motion**: when the head turns, points on
    /// the face move at different velocities according to relief, and a flat
    /// surface - paper, screen - cannot produce that field.
    ///
    /// Respostas:
    /// - `200 OK` - `{ nonce, steps, expires_in }`
    /// - `422` - body inválido: token vazio ou campo desconhecido (medido no
    ///  ambiente em execução - o `ValidatedJson` responde 422, e não
    ///  400, e a rota declara o que ela realmente devolve)
    /// - `401` - ingress inexistente, expirado ou já consumido
    /// - `403` - teto de emissões estourado; o ingress foi revogado
    /// - `503` - `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/ingress/challenge` (pública)
    #[inline]
    pub fn ingress_challenge(&self, body: &IngressBody) -> Call<IngressChallengeResponse> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/auth/ingress/challenge", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/ingress/complete` - public route; trades the ingress for a session.
    ///
    /// # Two success outcomes, not one
    ///
    /// `200` with `additional_factor_required: true` is **not** a failure: it is the
    ///  path for insufficient evidence, and the ingress stays valid. At
    /// login the metric that hurts is FNMR - refusing on model uncertainty locks a
    /// legitimate user out of the product *now*. Only the session-issuing branch
    /// sets the `fz_session` cookie.
    ///
    /// Respostas:
    /// - `200 OK` - `{ token, user_id, tenant_id, expires_in }` ou
    ///  `{ additional_factor_required: true }`
    /// - `422` - body inválido: token vazio ou campo desconhecido (medido no
    ///  ambiente em execução - o `ValidatedJson` responde 422, e não
    ///  400, e a rota declara o que ela realmente devolve)
    /// - `401` - ingress inexistente, expirado ou já consumido
    /// - `403` - recusa ou teto de tentativas; o ingress foi revogado
    /// - `503` - `iam` ou o verificador indisponível
    ///
    /// Rota: `POST /v1/auth/ingress/complete` (pública)
    #[inline]
    pub fn ingress_complete(&self, body: &IngressBody) -> Call<IngressCompleteResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/ingress/complete", &[]).public();
        call.set_json(body);
        call
    }

    /// Introspecção (RFC 7662) do token `fzoa_` ou `fzat_`, só para app interno.
    ///
    /// Exige token `fzat_` de app interno com `docs:read` no `Authorization`. O
    /// `fzoa_` só está ativo com a conexão viva e a pessoa ainda membro com
    /// `ia.documentacao.conectar`. Um `fzat_` devolve `token_type: "app"`, com
    /// `sub` e `organization_id` nulos.
    ///
    /// Rota: `POST /v1/auth/oauth/introspect`
    #[inline]
    pub fn introspect(&self, body: &McpIntrospectForm) -> Call<McpIntrospectionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/oauth/introspect", &[]);
        call.set_form(body);
        call
    }

    /// Emite o código de uso único para um app interno.
    ///
    /// O código leva a sessão da pessoa para o app: vale 60 s, serve uma vez e
    /// fica preso ao usuário, à organização da sessão e ao app. O endereço de
    /// volta é o do registro, nunca do pedido.
    ///
    /// - `app_id`: Id do app no registro (ex.: `fzc_treinamento`; `treinamento` também serve)
    ///
    /// Rota: `POST /v1/auth/apps/{app_id}/code`
    #[inline]
    pub fn issue_code(&self, app_id: &str) -> Call<AppCodeDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/auth/apps/{app_id}/code",
            &[&app_id],
        )
    }

    /// Volta para o escritório.
    ///
    /// Troca a sessão no cliente pela sessão do escritório. O token anterior
    /// deixa de valer.
    ///
    /// Rota: `POST /v1/auth/accountant/leave`
    #[inline]
    pub fn leave_client(&self) -> Call<AccountantSessionSwitchDto> {
        Call::json(&self.0, Method::POST, "/v1/auth/accountant/leave", &[])
    }

    /// Lista os apps internos autorizados.
    ///
    /// Apps internos da Ferrazio ativos e com endereço de volta (a Central de
    /// Treinamento), para a central de integrações, com a última autorização da
    /// organização da sessão (`null` = nunca). Nunca expõe segredo.
    ///
    /// Rota: `GET /v1/auth/apps`
    #[inline]
    pub fn list_apps(&self) -> Call<AuthorizedAppListDto> {
        Call::json(&self.0, Method::GET, "/v1/auth/apps", &[])
    }

    /// Lista os clientes do contador.
    ///
    /// Só com a sessão do escritório: de dentro de um cliente, volte primeiro.
    ///
    /// Rota: `GET /v1/auth/accountant/clients`
    #[inline]
    pub fn list_clients(&self) -> ops::ListClients {
        ops::ListClients(Call::json(
            &self.0,
            Method::GET,
            "/v1/auth/accountant/clients",
            &[],
        ))
    }

    /// Lista as conexões de IA (clientes MCP) da organização.
    ///
    /// Cliente, quem consentiu, escopos, criação e último uso das conexões vivas
    /// da organização da sessão.
    ///
    /// Rota: `GET /v1/auth/oauth/connections`
    #[inline]
    pub fn list_connections(&self) -> Call<McpConnectionListDto> {
        Call::json(&self.0, Method::GET, "/v1/auth/oauth/connections", &[])
    }

    /// Lista as conexões de IA que a própria pessoa abriu.
    ///
    /// Só as vivas, na organização da sessão. As dos colegas não aparecem.
    ///
    /// Rota: `GET /v1/auth/oauth/connections/mine`
    #[inline]
    pub fn list_my_connections(&self) -> Call<McpConnectionListDto> {
        Call::json(&self.0, Method::GET, "/v1/auth/oauth/connections/mine", &[])
    }

    /// `POST /v1/auth/login` - public route.
    ///
    /// # Why 200 for MFA-required?
    ///
    /// Respostas:
    /// - `200 OK`: `{ token, user_id, tenant_id, expires_in, mfa_required: false }` (login direto)
    /// - `200 OK`: `{ mfa_required: true, mfa_challenge_token }` (MFA necessário)
    /// - `200 OK`: `{ tenant_choice_required: true, choice_token, tenants }` (entrada
    ///  pelo hub sem empresa definida; segue em `POST /v1/auth/login/tenant`)
    /// - `200 OK`: `{ step: "verification", verification_token, channels }` (entrada
    ///  fora do padrão da conta; segue em `POST /v1/auth/login/verification/send`)
    /// - `400`: body inválido / campos vazios
    /// - `401`: credenciais erradas
    /// - `403`: usuário bloqueado/inativo
    /// - `503`: `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/login` (pública)
    #[inline]
    pub fn login(&self, body: &LoginBody) -> Call<LoginResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/login", &[]).public();
        call.set_json(body);
        call
    }

    /// Encerra na hora a sessão que o link "Não fui eu" do aviso de entrada aponta.
    ///
    /// Link errado, de sessão que já acabou e link já usado respondem igual
    /// (`422` `login_revoke_link_invalid`), para não dizer quais sessões existem.
    ///
    /// Rota: `POST /v1/auth/login-alert/not-me` (pública)
    #[inline]
    pub fn login_alert_not_me(&self, body: &NotMeBody) -> Call<()> {
        let mut call =
            Call::empty(&self.0, Method::POST, "/v1/auth/login-alert/not-me", &[]).public();
        call.set_json(body);
        call
    }

    /// `GET /v1/auth/login-domain` - tenant dono do host do login.
    ///
    /// Quem chama é o servidor do front, a cada host que ele ainda não conhece.
    /// Só domínio provado, não revogado e com certificado ativo responde: o
    /// domínio que ainda não serve login cai no 404, e o front mostra a página
    /// neutra de domínio não configurado.
    ///
    /// Rota: `GET /v1/auth/login-domain` (pública)
    #[inline]
    pub fn login_domain(&self, host: &str) -> Call<IamLoginDomainDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/auth/login-domain", &[]).public();
        call.set_query("host", &host);
        call
    }

    /// `POST /v1/auth/login/tenant`: rota pública; conclui a entrada pelo hub no
    /// tenant escolhido.
    ///
    /// O login pelo hub com a senha aceita em mais de uma empresa (ou numa que só
    /// deixa entrar pelo próprio domínio) devolve `tenant_choice_required: true`,
    /// um `choice_token` e a lista. O cliente volta aqui com o token e a escolha;
    /// o `iam` só aceita um tenant da lista, uma vez, em até 5 minutos.
    ///
    /// Respostas:
    /// - `200 OK`: sessão emitida (`mfa_required: false`) ou desafio de MFA
    /// - `422`: body inválido (token vazio, tenant fora do formato, campo a mais)
    /// - `401`: token vencido, já usado ou tenant fora da lista
    /// - `503`: `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/login/tenant` (pública)
    #[inline]
    pub fn login_tenant(&self, body: &LoginTenantBody) -> Call<LoginResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/login/tenant", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/login/verification/send`: rota pública; manda o código da
    /// verificação de entrada fora do padrão.
    ///
    /// A pessoa escolhe o canal e digita o contato inteiro; o `iam` só manda o
    /// código (6 dígitos, 10 minutos, uso único) se o contato bater com o da
    /// conta. Contato errado, token vencido ou tentativas esgotadas dão a mesma
    /// recusa, para não revelar qual dado está certo.
    ///
    /// Respostas:
    /// - `200 OK`: código enviado, `expires_in` em segundos
    /// - `400`: `login_verification_invalid` (token vencido, contato errado, limite)
    /// - `422`: body inválido
    /// - `503`: `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/login/verification/send` (pública)
    #[inline]
    pub fn login_verification_send(
        &self,
        body: &LoginVerificationSendBody,
    ) -> Call<LoginVerificationSentResponse> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/auth/login/verification/send",
            &[],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/login/verification/verify`: rota pública; confere o código
    /// e conclui a entrada.
    ///
    /// Código certo consome a verificação e segue o login de onde parou: sessão
    /// com cookie, desafio de MFA ou escolha de empresa, nas mesmas formas do
    /// `POST /v1/auth/login`.
    ///
    /// Respostas:
    /// - `200 OK`: sessão emitida, desafio de MFA ou escolha de empresa
    /// - `400`: `login_verification_invalid` (código errado, vencido ou limite)
    /// - `422`: body inválido
    /// - `503`: `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/login/verification/verify` (pública)
    #[inline]
    pub fn login_verification_verify(
        &self,
        body: &LoginVerificationVerifyBody,
    ) -> Call<LoginResponse> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/auth/login/verification/verify",
            &[],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/logout` - public route; invalidates the session token in `auth`.
    ///
    /// Extracts the token do header `Authorization` (prefixo `Bearer`/`bearer`,
    /// case-insensitive) ou do cookie `fz_session`, e **aguarda** a invalidação no
    /// `auth` antes de responder.
    ///
    /// # Idempotency
    ///
    /// Logging out an already-invalidated or non-existent session is not an error. Returning
    /// `404` or `401` would leak session existence information and would break clients that
    /// retry logout on network failure. O `iam` implementa isso: token inexistente
    /// devolve `Ok`.
    ///
    /// # Security invariant
    ///
    /// Respostas:
    /// - `204 No Content` - sessão invalidada (ou já estava inativa). Sem corpo.
    /// - `422 Unprocessable Entity`: nenhum token de sessão (nem `Authorization:
    ///  Bearer`, nem o cookie `fz_session`) ou token mal formatado.
    /// - `503 Service Unavailable` - `iam` indisponível: a sessão **não** foi
    ///  invalidada e o cliente deve repetir.
    ///
    /// Rota: `POST /v1/auth/logout`
    #[inline]
    pub fn logout(&self) -> Call<()> {
        Call::empty(&self.0, Method::POST, "/v1/auth/logout", &[])
    }

    /// Retorna dados da sessão autenticada. Útil para smoke test do fluxo de autenticação.
    ///
    /// Resposta: `200 OK` com `user_id`, `tenant_id`, `tenant_name`,
    /// `organization_id` (nullable), `member_id` (nullable), `mfa_passed`.
    ///
    /// ⚠️ **`tenant_name` existe porque o cliente não tinha de onde tirá-lo.** A
    /// resposta trazia só Snowflakes, e a gestão de tenants é superfície de
    /// operador (`platform_admin`), fora do alcance de quem opera. Sem um nome, a
    /// tela que precisa dizer "você está nesta empresa" ou inventa um texto ou não
    /// diz nada. O nome vem do próprio tenant da sessão, nunca de parâmetro do
    /// cliente, então não há como pedir o nome de outro tenant por aqui.
    ///
    /// A busca é **best-effort**: `iam` fora do ar devolve nome vazio, e a
    /// sessão continua sendo respondida. Perder o rótulo não pode derrubar a
    /// checagem de sessão, da qual todo o resto da aplicação depende.
    ///
    /// Rota: `GET /v1/auth/me`
    #[inline]
    pub fn me(&self) -> Call<MeResponse> {
        Call::json(&self.0, Method::GET, "/v1/auth/me", &[])
    }

    /// O app interno confere a membership de uma pessoa.
    ///
    /// Só com token `fzat_` do app, com o escopo `iam:membership_read`.
    ///
    /// Rota: `GET /v1/auth/apps/membership`
    #[inline]
    pub fn membership(&self, user_id: &str, organization_id: &str) -> ops::Membership {
        let mut call = Call::json(&self.0, Method::GET, "/v1/auth/apps/membership", &[]);
        call.set_query("user_id", &user_id);
        call.set_query("organization_id", &organization_id);
        ops::Membership(call)
    }

    /// Metadados do servidor de autorização OAuth 2.1 (RFC 8414).
    ///
    /// Público e estático: issuer, endpoints, escopos de `docs` e de `platform`,
    /// PKCE só `S256`, cliente público (`none`), `iss` no retorno (RFC 9207) e
    /// suporte a CIMD (o `client_id` pode ser a URL do documento do cliente).
    ///
    /// Rota: `GET /.well-known/oauth-authorization-server` (pública)
    #[inline]
    pub fn metadata(&self) -> Call<AuthorizationServerMetadataDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/.well-known/oauth-authorization-server",
            &[],
        )
        .public()
    }

    /// `POST /v1/auth/password-reset/confirm`: rota pública.
    ///
    /// Confirma o reset de senha usando o token de uso único. O token é consumido
    /// na primeira chamada bem-sucedida: tentativas repetidas retornam `422`.
    ///
    /// Respostas:
    /// - `200 OK`: `{}`, senha atualizada com sucesso
    /// - `400`: corpo malformado
    /// - `422`: token inválido, expirado ou já usado, ou senha fora do tamanho
    /// - `503`: `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/password-reset/confirm` (pública)
    #[inline]
    pub fn password_reset_confirm(&self, body: &PasswordResetConfirmBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/auth/password-reset/confirm",
            &[],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/password-reset/request` - public route; requests a password-reset email.
    ///
    /// Triggers a reset-link email to the supplied address. **Always returns `200 OK`**
    /// regardless of whether the email exists in the system. `auth` unavailable) are also swallowed for the same reason -
    /// a `503` response would reveal that the email was known and the API was contacted.
    ///
    /// Respostas:
    /// - `400` - body inválido / campos ausentes
    ///
    /// Rota: `POST /v1/auth/password-reset/request` (pública)
    #[inline]
    pub fn password_reset_request(&self, body: &PasswordResetRequestBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/auth/password-reset/request",
            &[],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Aprova um plano da I.A., com ou sem o código do autenticador.
    ///
    /// A pessoa manda o plano, o hash que viu na tela e, se o plano tiver passo de
    /// nível 4, o código. O código vai direto ao serviço de identidade e nunca
    /// passa pela I.A. Sem código, a prova cobre só os passos que pedem aprovação;
    /// com código, cobre todos. A lista de passos restringe a prova aos que a
    /// pessoa confirmou. A prova vale 5 minutos, só para este plano, e cada passo
    /// roda uma vez. A sessão não muda: quem não tinha cumprido o segundo fator
    /// continua sem ele nas outras rotas.
    ///
    /// Rota: `POST /v1/auth/plan-proofs`
    #[inline]
    pub fn prove_plan(&self, body: &PlanProofBody) -> Call<PlanProofDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/plan-proofs", &[]);
        call.set_json(body);
        call
    }

    /// Deixa de ser contador do cliente.
    ///
    /// O vínculo termina e o escritório perde o acesso à organização do cliente.
    ///
    /// - `link_id`: ID do vínculo
    ///
    /// Rota: `DELETE /v1/auth/accountant/clients/{link_id}`
    #[inline]
    pub fn quit_client(&self, link_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/auth/accountant/clients/{link_id}",
            &[&link_id],
        )
    }

    /// Registro dinâmico de cliente MCP (RFC 7591), sem segredo.
    ///
    /// Fallback para o cliente que não publica documento CIMD. Devolve um
    /// `client_id` `fzdc_`; o cliente é público e usa PKCE.
    ///
    /// Rota: `POST /oauth/register` (pública)
    #[inline]
    pub fn register(&self, body: &McpRegisterBody) -> Call<McpRegisteredClientDto> {
        let mut call = Call::json(&self.0, Method::POST, "/oauth/register", &[]).public();
        call.set_json(body);
        call
    }

    /// Revoga o token e a conexão inteira dele (RFC 7009).
    ///
    /// Aceita o `fzoa_` ou o `fzor_`. Token desconhecido ou já revogado também
    /// responde `200`, como pede a RFC 7009 §2.2.
    ///
    /// Rota: `POST /oauth/revoke` (pública)
    #[inline]
    pub fn revoke(&self, body: &McpRevokeForm) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::POST, "/oauth/revoke", &[]).public();
        call.set_form(body);
        call
    }

    /// Revoga uma conexão de IA da organização.
    ///
    /// Os tokens de acesso e de renovação da conexão param de valer na hora.
    ///
    /// - `id`: Id da conexão
    ///
    /// Rota: `DELETE /v1/auth/oauth/connections/{id}`
    #[inline]
    pub fn revoke_connection(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/auth/oauth/connections/{id}",
            &[&id],
        )
    }

    /// Desconecta uma IA que a própria pessoa conectou.
    ///
    /// Vale também para quem já perdeu a permissão de conectar.
    ///
    /// - `id`: Id da conexão
    ///
    /// Rota: `DELETE /v1/auth/oauth/connections/mine/{id}`
    #[inline]
    pub fn revoke_my_connection(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/auth/oauth/connections/mine/{id}",
            &[&id],
        )
    }

    /// Troca o código (com PKCE) ou renova (rotação com detecção de reuso).
    ///
    /// `authorization_code` pede `code`, `redirect_uri`, `client_id`,
    /// `code_verifier` e `resource`; o código vale 60 s e uma vez só (reapresentado,
    /// revoga a conexão). `refresh_token` devolve outro par; reusar o antigo
    /// revoga a conexão inteira. O `access_token` (`fzoa_`) vale 1 hora.
    ///
    /// Rota: `POST /oauth/token` (pública)
    #[inline]
    pub fn token(&self, body: &McpTokenForm) -> Call<McpTokenDto> {
        let mut call = Call::json(&self.0, Method::POST, "/oauth/token", &[]).public();
        call.set_form(body);
        call
    }
}
