//! Rotas do módulo `iam`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AccountantInviteBody, AccountantInvitedDto, AddMemberBody, AddressAddBody, AddressUpdateBody,
    ApiKeyCreatedDto, ApiKeyListDto, ApiKeySessionDto, AppClientCreatedDto, AppClientDisabledDto,
    AppClientDto, AppClientIssuedSecretDto, AppClientListDto, AppDeviceListDto, AppInstallationDto,
    AppInstallationListDto, AppUninstallDto, AuthorizeApproveBody, AuthorizeDenyBody,
    AuthorizeRedirectDto, BillingContactBody, CacheGrantDto, CachePolicyDto, CashOperatorDto,
    CompanyLookup, CreateApiKeyBody, CreateAppClientBody, CreateGroupBody, CreateIamThemeBody,
    CreateOrganizationBody, CreateOrganizationUnitBody, CreatePublishableKeyBody, CreateRoleBody,
    DuplicateIamThemeBody, EmailAddBody, EmailUpdateBody, GrantPermissionBody, HookJwks,
    IamActiveThemeDto, IamDomainDto, IamDomainVerifyDto, IamEffectivePermissionListDto,
    IamFiscalPeriodPolicyDto, IamGroupSummaryDto, IamIdpDto, IamIdpListDto, IamMemberAccessDto,
    IamMemberDto, IamMemberRoleListDto, IamMemberUnitListDto, IamMyMembershipDto,
    IamOrganizationAppearanceBody, IamOrganizationAppearanceDto, IamOrganizationSummaryDto,
    IamOrganizationUnitSummaryDto, IamPermissionCatalogDto, IamResolvedUserListDto,
    IamRolePermissionDto, IamRolePermissionListDto, IamRoleSummaryDto, IamSsoPolicyDto,
    IamSubtreeDto, IamThemeVersionBody, IamThemesDocumentDto, IdpBody, InviteBody,
    IssueApiKeySessionBody, IssueCacheGrantBody, LoginDomainOnlyBody, LoginDomainOnlyDto,
    LoginInviteSentDto, LoginPasswordResetSentDto, MemberCreateBody, MemberResolveUsersBody,
    MemberRoleBody, MemberStatusBody, MemberUnitBody, OAuthForm, OAuthTokenDto,
    PartnerCheckVerificationDto, PartnerCreateOrganizationDto, PartnerCreatedOrganizationDto,
    PartnerGrantModulesDto, PartnerModulesDto, PartnerOrganizationDto, PartnerPreinstallDto,
    PartnerSendVerificationDto, PartnerTokenDto, PartnerVerificationCheckedDto,
    PartnerVerificationSentDto, PersonAdditionalDataBody, PersonAdditionalDataDto,
    PersonAddressListDto, PersonAddressRecordDto, PersonAliasesDto, PersonBankAccount,
    PersonBankAccountAddBody, PersonBankAccountList, PersonBillingProfileDto, PersonCreateBody,
    PersonDetailsDto, PersonEmailListDto, PersonEmailRecordDto, PersonIndividualBody,
    PersonIndividualDetailsDto, PersonLegalBody, PersonLegalDetailsDto, PersonLink,
    PersonLinkAddBody, PersonLinkList, PersonLinkRole, PersonLinkRoleBody, PersonLinkRoleList,
    PersonLinkUpdateBody, PersonLookupBody, PersonMergeBody, PersonMergeDto, PersonPhoneListDto,
    PersonPhoneRecordDto, PersonPixKeyListDto, PersonPixKeyRecordDto, PersonSettingsDto,
    PersonSummaryDto, PersonTagsBody, PersonUpdateBody, PhoneAddBody, PhoneUpdateBody,
    PixKeyAddBody, PublishableKeyDto, PublishableKeyListDto, PublishableKeyOriginBody,
    PutCachePolicyBody, RegisterAppDeviceBody, RegisterAppDeviceDto, RegisterIamDomainBody,
    SetFiscalPeriodPolicyBody, SetMyCashPinBody, SetSettingsBody, SheetImportBody,
    SheetImportReportDto, SsoPolicyBody, SupervisorCheckBody, SupervisorCheckDto,
    UpdateAppClientBody, UpdateGroupBody, UpdateIamThemeBody, UpdateMemberCashOperatorBody,
    UpdateOrganizationBody, UpdateOrganizationUnitBody, UpdateRoleBody, UserPreferenceDto,
    UserPreferencePutBody,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `iam`. Acesso: `fz.iam()`.
#[derive(Debug, Clone)]
pub struct Iam(pub(crate) Ferrazio);

impl Iam {
    /// Rotas de `iam.api_keys`.
    pub fn api_keys(&self) -> ApiKeys {
        ApiKeys(self.0.clone())
    }

    /// Rotas de `iam.app_devices`.
    pub fn app_devices(&self) -> AppDevices {
        AppDevices(self.0.clone())
    }

    /// Rotas de `iam.appearance`.
    pub fn appearance(&self) -> Appearance {
        Appearance(self.0.clone())
    }

    /// Rotas de `iam.apps`.
    pub fn apps(&self) -> Apps {
        Apps(self.0.clone())
    }

    /// Rotas de `iam.cadastro`.
    pub fn cadastro(&self) -> Cadastro {
        Cadastro(self.0.clone())
    }

    /// Rotas de `iam.cash_operator`.
    pub fn cash_operator(&self) -> CashOperator {
        CashOperator(self.0.clone())
    }

    /// Rotas de `iam.domains`.
    pub fn domains(&self) -> Domains {
        Domains(self.0.clone())
    }

    /// Rotas de `iam.fiscal`.
    pub fn fiscal(&self) -> Fiscal {
        Fiscal(self.0.clone())
    }

    /// Rotas de `iam.groups`.
    pub fn groups(&self) -> Groups {
        Groups(self.0.clone())
    }

    /// Rotas de `iam.idps`.
    pub fn idps(&self) -> Idps {
        Idps(self.0.clone())
    }

    /// Rotas de `iam.locations`.
    pub fn locations(&self) -> Locations {
        Locations(self.0.clone())
    }

    /// Rotas de `iam.members`.
    pub fn members(&self) -> Members {
        Members(self.0.clone())
    }

    /// Rotas de `iam.organizations`.
    pub fn organizations(&self) -> Organizations {
        Organizations(self.0.clone())
    }

    /// Rotas de `iam.parceiros`.
    pub fn parceiros(&self) -> Parceiros {
        Parceiros(self.0.clone())
    }

    /// Rotas de `iam.publishable_keys`.
    pub fn publishable_keys(&self) -> PublishableKeys {
        PublishableKeys(self.0.clone())
    }

    /// Rotas de `iam.roles`.
    pub fn roles(&self) -> Roles {
        Roles(self.0.clone())
    }

    /// Rotas de `iam.teams`.
    pub fn teams(&self) -> Teams {
        Teams(self.0.clone())
    }

    /// Rotas de `iam.units`.
    pub fn units(&self) -> Units {
        Units(self.0.clone())
    }
}

/// Rotas de `iam.api_keys`. Acesso: `fz.iam().api_keys()`.
#[derive(Debug, Clone)]
pub struct ApiKeys(pub(crate) Ferrazio);

impl ApiKeys {
    /// `POST /v1/iam/api-keys` - emite uma nova API key.
    ///
    /// Retorna 201 com o registro **e o `secret` bruto** - este é o ÚNICO momento em
    /// que o segredo é exposto; o cliente deve guardá-lo.
    ///
    /// A chave nasce na organização ativa de quem emite. Por padrão vale só nela:
    /// pedido com `X-Organization-Id` de outra organização é recusado com `404`.
    ///
    /// Com `organization_scope = "subtree"` a mesma chave serve à organização
    /// ativa e a toda organização abaixo dela, inclusive as criadas depois. Cada
    /// pedido escolhe a organização pelo `X-Organization-Id` (sem ele, a
    /// organização em que a chave nasceu). O escopo de permissões é um só, e em
    /// cada organização a chave age com o vínculo que o dono tem ali: onde ele
    /// não tem vínculo ativo, ou fora da sub-árvore, a resposta é `404`.
    ///
    /// Limites do usuário: no máximo `max_active` chaves ativas (`409` na seguinte)
    /// e `max_creations_per_hour` criações por hora, contando as revogadas (`429`).
    /// A regra da casa é 10 e 3; o suporte concede outros números a um usuário, e a listagem devolve os que valem. A validade vai até 2 anos:
    /// `expires_on` além disso e campo desconhecido (como o antigo
    /// `organizations`) são recusados com `422`.
    ///
    /// Rota: `POST /v1/iam/api-keys`
    #[inline]
    pub fn create(&self, body: &CreateApiKeyBody) -> Call<ApiKeyCreatedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/api-keys", &[]);
        call.set_json(body);
        call
    }

    /// Troca uma API key por um token de sessão temporário.
    ///
    /// Uma chave nunca ganha permissão trocando
    /// por token.
    ///
    /// # Errors
    /// - `404` - chave inválida/expirada/revogada.
    /// - `429` - a janela de 24h ainda não virou (`Retry-After` traz o prazo).
    /// - `503` - `iam` fora do ar.
    ///
    /// Rota: `POST /v1/auth/api-key/token` (pública)
    #[inline]
    pub fn issue_session(&self, body: &IssueApiKeySessionBody) -> Call<ApiKeySessionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/api-key/token", &[]).public();
        call.set_json(body);
        call
    }

    /// `GET /v1/iam/api-keys` - lista as chaves do usuário (sem segredos).
    ///
    /// Lista as chaves do próprio usuário, **sem segredo**: o valor da chave só existe
    /// na resposta da criação e nunca mais é recuperável.
    ///
    /// É assim de propósito: chave que pode ser relida depois é chave que vaza duas
    /// vezes. Perdeu, cria outra e revoga a antiga. A tela mostra "x/N"
    /// com eles; não existe rota para o próprio usuário mudar esses números.
    ///
    /// Pedido feito com chave de API vê só as chaves da organização em que ele
    /// roda, mais as das outras organizações da sub-árvore quando a chave vale
    /// nela: as do mesmo usuário fora desse alcance ficam de fora.
    ///
    /// Rota: `GET /v1/iam/api-keys`
    #[inline]
    pub fn list(&self) -> Call<ApiKeyListDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/api-keys", &[])
    }

    /// `DELETE /v1/iam/api-keys/{key_id}` - revoga uma chave do usuário.
    ///
    /// Revoga a chave imediatamente: a próxima requisição que a usar já é recusada.
    ///
    /// Revogar não apaga o rastro de auditoria do que a chave fez, que é justamente o
    /// que se quer investigar quando uma chave é revogada às pressas.
    ///
    /// Pedido feito com chave de API só revoga chave do alcance dela (a
    /// organização do pedido e, em chave de sub-árvore, as descendentes): a de
    /// outra organização responde `404`, como a inexistente.
    ///
    /// - `key_id`: ID da chave a revogar
    ///
    /// Rota: `DELETE /v1/iam/api-keys/{key_id}`
    #[inline]
    pub fn revoke(&self, key_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/iam/api-keys/{key_id}",
            &[&key_id],
        )
    }
}

/// Rotas de `iam.app_devices`. Acesso: `fz.iam().app_devices()`.
#[derive(Debug, Clone)]
pub struct AppDevices(pub(crate) Ferrazio);

impl AppDevices {
    /// `GET /v1/iam/cache-policy` - a política do cache offline da organização.
    ///
    /// Devolve se o cache offline do app está ligado na organização e o prazo do
    /// grant. Desligada por padrão.
    ///
    /// Rota: `GET /v1/iam/cache-policy`
    #[inline]
    pub fn get_cache_policy(&self) -> Call<CachePolicyDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/cache-policy", &[])
    }

    /// `POST /v1/iam/cache-grants` - emite o grant do cache offline do aparelho.
    ///
    /// A API junta as ações efetivas do membro e os módulos contratados que a
    /// sessão alcança; o IAM decide as coleções por eles.
    ///
    /// Rota: `POST /v1/iam/cache-grants`
    #[inline]
    pub fn issue_cache_grant(&self, body: &IssueCacheGrantBody) -> Call<CacheGrantDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/cache-grants", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/iam/app-devices` - os aparelhos vivos da própria pessoa.
    ///
    /// Lista os aparelhos do app registrados pela pessoa da sessão. Só
    /// sessão humana: chave de API recebe `403`.
    ///
    /// Rota: `GET /v1/iam/app-devices`
    #[inline]
    pub fn list_app_devices(&self) -> Call<AppDeviceListDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/app-devices", &[])
    }

    /// `GET /v1/iam/members/{member_id}/app-devices` - os aparelhos de um membro.
    ///
    /// Leitura do administrador da organização sobre os aparelhos do app de um
    /// membro, para achar o que foi perdido.
    ///
    /// - `member_id`: Membro da organização da sessão
    ///
    /// Rota: `GET /v1/iam/members/{member_id}/app-devices`
    #[inline]
    pub fn list_member_app_devices(&self, member_id: &str) -> Call<AppDeviceListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/iam/members/{member_id}/app-devices",
            &[&member_id],
        )
    }

    /// `PUT /v1/iam/cache-policy` - grava a política. Desligar faz a próxima
    /// emissão de todo aparelho da organização responder `policy_off`.
    ///
    /// A política vale para a organização da sessão inteira; o app recebe a recusa
    /// na próxima abertura online e apaga o cache.
    ///
    /// Rota: `PUT /v1/iam/cache-policy`
    #[inline]
    pub fn put_cache_policy(&self, body: &PutCachePolicyBody) -> Call<CachePolicyDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/iam/cache-policy", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/iam/app-devices` - registra o aparelho do app da sessão.
    ///
    /// Idempotente pelo id e pela chave: repetir devolve o mesmo aparelho com
    /// `200`. O aparelho removido nunca volta; o app gera outro id.
    ///
    /// Rota: `POST /v1/iam/app-devices`
    #[inline]
    pub fn register_app_device(&self, body: &RegisterAppDeviceBody) -> Call<RegisterAppDeviceDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/app-devices", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/iam/app-devices/{device_id}` - remove um aparelho próprio (o
    /// celular perdido sai de outro aparelho).
    ///
    /// O aparelho removido tem o próximo pedido de grant recusado com
    /// `device_removed`, e o app apaga o cache offline dele.
    ///
    /// - `device_id`: Id do aparelho
    ///
    /// Rota: `DELETE /v1/iam/app-devices/{device_id}`
    #[inline]
    pub fn remove_app_device(&self, device_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/iam/app-devices/{device_id}",
            &[&device_id],
        )
    }

    /// `DELETE /v1/iam/members/{member_id}/app-devices/{device_id}` - o
    /// administrador tira o aparelho de quem o perdeu.
    ///
    /// O aparelho removido tem o próximo pedido de grant recusado com
    /// `device_removed`, e o app apaga o cache offline dele.
    ///
    /// - `member_id`: Membro da organização da sessão
    /// - `device_id`: Id do aparelho
    ///
    /// Rota: `DELETE /v1/iam/members/{member_id}/app-devices/{device_id}`
    #[inline]
    pub fn remove_member_app_device(&self, member_id: &str, device_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/iam/members/{member_id}/app-devices/{device_id}",
            &[&member_id, &device_id],
        )
    }
}

/// Rotas de `iam.appearance`. Acesso: `fz.iam().appearance()`.
#[derive(Debug, Clone)]
pub struct Appearance(pub(crate) Ferrazio);

impl Appearance {
    /// `POST /v1/iam/themes/{id}/activate` - ativa o tema.
    ///
    /// Exige `organization.update`. Toda escrita manda a `version` lida em
    /// `expected_version` e devolve o documento inteiro, já com a versão nova.
    ///
    /// - `id`: Id do tema a ativar (`th_...`)
    ///
    /// Rota: `POST /v1/iam/themes/{id}/activate`
    #[inline]
    pub fn activate_theme(
        &self,
        id: &str,
        body: &IamThemeVersionBody,
    ) -> Call<IamThemesDocumentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/iam/themes/{id}/activate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/iam/themes/organization` - apaga a camada da organização ativa.
    ///
    /// Idempotente: sem camada gravada também é `204`. A organização é a ativa
    /// da sessão; exige `organization.update`.
    ///
    /// Rota: `DELETE /v1/iam/themes/organization`
    #[inline]
    pub fn clear_organization_appearance(&self) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/iam/themes/organization", &[])
    }

    /// `POST /v1/iam/themes` - cria um tema.
    ///
    /// Exige `organization.update`. Toda escrita manda a `version` lida em
    /// `expected_version` e devolve o documento inteiro, já com a versão nova.
    /// Com `activate`, o tema novo já sai ativo.
    ///
    /// Rota: `POST /v1/iam/themes`
    #[inline]
    pub fn create_theme(&self, body: &CreateIamThemeBody) -> Call<IamThemesDocumentDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/themes", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/iam/themes/deactivate` - volta ao tema do site.
    ///
    /// Exige `organization.update`. Toda escrita manda a `version` lida em
    /// `expected_version` e devolve o documento inteiro, já com a versão nova.
    ///
    /// Rota: `POST /v1/iam/themes/deactivate`
    #[inline]
    pub fn deactivate_theme(&self, body: &IamThemeVersionBody) -> Call<IamThemesDocumentDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/themes/deactivate", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/iam/themes/{id}` - apaga um tema que não é o ativo.
    ///
    /// Exige `organization.update`. A versão lida vai na query
    /// (`expected_version`), e a resposta é o documento sem o tema.
    ///
    /// - `id`: Id do tema (`th_...`)
    ///
    /// Rota: `DELETE /v1/iam/themes/{id}`
    #[inline]
    pub fn delete_theme(&self, id: &str, expected_version: i64) -> Call<IamThemesDocumentDto> {
        let mut call = Call::json(&self.0, Method::DELETE, "/v1/iam/themes/{id}", &[&id]);
        call.set_query("expected_version", &expected_version);
        call
    }

    /// `POST /v1/iam/themes/{id}/duplicate` - copia o tema.
    ///
    /// O nome da cópia é "Nome (cópia)", "Nome (cópia 2)" e assim por diante.
    /// Exige `organization.update`. Toda escrita manda a `version` lida em
    /// `expected_version` e devolve o documento inteiro, já com a versão nova.
    ///
    /// - `id`: Id do tema a copiar (`th_...`)
    ///
    /// Rota: `POST /v1/iam/themes/{id}/duplicate`
    #[inline]
    pub fn duplicate_theme(
        &self,
        id: &str,
        body: &DuplicateIamThemeBody,
    ) -> Call<IamThemesDocumentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/iam/themes/{id}/duplicate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/iam/themes/active` - o que a tela de quem está logado precisa
    /// para se pintar.
    ///
    /// Só exige sessão: todo mundo logado precisa da cor da própria tela.
    ///
    /// Rota: `GET /v1/iam/themes/active`
    #[inline]
    pub fn get_active_theme(&self) -> Call<IamActiveThemeDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/themes/active", &[])
    }

    /// `GET /v1/iam/themes` - o documento de temas do tenant.
    ///
    /// Lista limitada pelo teto de 30 temas, por isso sem cursor. A `version`
    /// lida aqui é a que toda escrita manda de volta em `expected_version`.
    ///
    /// Rota: `GET /v1/iam/themes`
    #[inline]
    pub fn get_themes(&self) -> Call<IamThemesDocumentDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/themes", &[])
    }

    /// `PUT /v1/iam/themes/organization` - grava a camada da organização ativa.
    ///
    /// A organização é a ativa da sessão, nunca uma do corpo. Exige
    /// `organization.update`; o template tem de estar liberado para o tenant.
    /// Sem versão: o último a gravar vence.
    ///
    /// Rota: `PUT /v1/iam/themes/organization`
    #[inline]
    pub fn set_organization_appearance(
        &self,
        body: &IamOrganizationAppearanceBody,
    ) -> Call<IamOrganizationAppearanceDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/iam/themes/organization", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/iam/themes/{id}` - grava o tema por cima.
    ///
    /// Exige `organization.update`. Toda escrita manda a `version` lida em
    /// `expected_version` e devolve o documento inteiro, já com a versão nova.
    ///
    /// - `id`: Id do tema (`th_...`)
    ///
    /// Rota: `PUT /v1/iam/themes/{id}`
    #[inline]
    pub fn update_theme(&self, id: &str, body: &UpdateIamThemeBody) -> Call<IamThemesDocumentDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/iam/themes/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.apps`. Acesso: `fz.iam().apps()`.
#[derive(Debug, Clone)]
pub struct Apps(pub(crate) Ferrazio);

impl Apps {
    /// `POST /v1/oauth/authorize/approve` - instala (ou amplia) na organização
    /// escolhida e devolve o endereço de volta com o código.
    ///
    /// A organização é a do corpo, não a da sessão: o `iam` confere nela o
    /// vínculo, `iam.apps.install` e cada escopo. O segundo fator
    /// tem de ter sido cumprido nesta sessão há no máximo 10 minutos.
    /// O `require_step_up_mfa` já barrou a sessão sem MFA, a de chave de API, a de
    /// aplicativo e a de suporte; aqui se confere a janela, pelo `issued_at` que o
    /// `iam` regrava no segundo fator.
    ///
    /// Rota: `POST /v1/oauth/authorize/approve`
    #[inline]
    pub fn authorize_approve(&self, body: &AuthorizeApproveBody) -> Call<AuthorizeRedirectDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/oauth/authorize/approve", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/oauth/authorize/deny` - recusa e devolve o endereço de volta.
    ///
    /// A pessoa recusa o consentimento do aplicativo: nada é instalado e
    /// a resposta traz o `redirect_uri` com `error=access_denied` e o `state` do
    /// pedido.
    ///
    /// Rota: `POST /v1/oauth/authorize/deny`
    #[inline]
    pub fn authorize_deny(&self, body: &AuthorizeDenyBody) -> Call<AuthorizeRedirectDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/oauth/authorize/deny", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/oauth/authorize` - valida o pedido e devolve o que a página mostra.
    ///
    /// Não grava nada. Com `redirect_uri` que não confere, a página mostra o erro
    /// e **não** volta ao aplicativo (RFC 6749 §4.1.2.1).
    ///
    /// Rota: `GET /v1/oauth/authorize`
    #[inline]
    pub fn authorize_preview(
        &self,
        response_type: &str,
        client_id: &str,
        redirect_uri: &str,
        code_challenge: &str,
        code_challenge_method: &str,
    ) -> ops::AppsAuthorizePreview {
        let mut call = Call::json(&self.0, Method::GET, "/v1/oauth/authorize", &[]);
        call.set_query("response_type", &response_type);
        call.set_query("client_id", &client_id);
        call.set_query("redirect_uri", &redirect_uri);
        call.set_query("code_challenge", &code_challenge);
        call.set_query("code_challenge_method", &code_challenge_method);
        ops::AppsAuthorizePreview(call)
    }

    /// `POST /v1/iam/apps/clients` - cadastra um aplicativo privado.
    ///
    /// Dono = organização da sessão. O segredo `fzcs_` volta uma vez, pendente
    /// até o primeiro uso.
    ///
    /// Rota: `POST /v1/iam/apps/clients`
    #[inline]
    pub fn create_client(&self, body: &CreateAppClientBody) -> Call<AppClientCreatedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/apps/clients", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/oauth/installation` - a instalação por trás do token `fzat_`.
    ///
    /// É o teste de conexão do aplicativo: escopos concedidos, organização e
    /// estado. O id vem da sessão, nunca do pedido.
    ///
    /// Rota: `GET /v1/oauth/installation`
    #[inline]
    pub fn current_installation(&self) -> Call<AppInstallationDto> {
        Call::json(&self.0, Method::GET, "/v1/oauth/installation", &[])
    }

    /// `DELETE /v1/iam/apps/installations/{id}` - desinstala.
    ///
    /// Revoga as sessões e a renovação do aplicativo, apaga o membro dele e
    /// publica `iam.app.installation.revoked`.
    ///
    /// - `id`: Id da instalação (Snowflake, em string)
    ///
    /// Rota: `DELETE /v1/iam/apps/installations/{id}`
    #[inline]
    pub fn delete_installation(&self, id: &str) -> Call<AppUninstallDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/iam/apps/installations/{id}",
            &[&id],
        )
    }

    /// `POST /v1/iam/apps/clients/{client_id}/disable` - desliga o aplicativo.
    ///
    /// As sessões `fzat_` das instalações caem na hora; as instalações ficam.
    /// Religar é só pela operação.
    ///
    /// - `client_id`: `fzc_...`
    ///
    /// Rota: `POST /v1/iam/apps/clients/{client_id}/disable`
    #[inline]
    pub fn disable_client(&self, client_id: &str) -> Call<AppClientDisabledDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/iam/apps/clients/{client_id}/disable",
            &[&client_id],
        )
    }

    /// `GET /v1/iam/apps/clients/{client_id}` - um aplicativo da organização.
    ///
    /// Aplicativo de outra organização, ou que não existe, responde 404 do mesmo
    /// jeito. Nenhum segredo volta aqui.
    ///
    /// - `client_id`: `fzc_...`
    ///
    /// Rota: `GET /v1/iam/apps/clients/{client_id}`
    #[inline]
    pub fn get_client(&self, client_id: &str) -> Call<AppClientDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/iam/apps/clients/{client_id}",
            &[&client_id],
        )
    }

    /// `GET /v1/iam/apps/clients` - aplicativos cadastrados pela organização.
    ///
    /// Todos os aplicativos que a organização da sessão cadastrou, ativos e
    /// desligados, com os metadados dos segredos. Nenhum segredo volta aqui.
    ///
    /// Rota: `GET /v1/iam/apps/clients`
    #[inline]
    pub fn list_clients(&self) -> Call<AppClientListDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/apps/clients", &[])
    }

    /// `GET /v1/iam/apps/installations` - aplicativos da organização ativa.
    ///
    /// Poucos por organização, por isso sem cursor.
    ///
    /// Rota: `GET /v1/iam/apps/installations`
    #[inline]
    pub fn list_installations(&self) -> Call<AppInstallationListDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/apps/installations", &[])
    }

    /// `GET /v1/oauth/signing-keys` - as chaves públicas de assinatura, para o
    /// aplicativo instalado conferir o que a plataforma assina. Mesma leitura de
    /// `GET /v1/hooks/signing-keys`.
    ///
    /// Publica as chaves públicas vigentes, sem segredo nenhum, para o aplicativo
    /// validar a assinatura dos webhooks.
    ///
    /// Rota: `GET /v1/oauth/signing-keys`
    #[inline]
    pub fn list_oauth_signing_keys(&self) -> Call<HookJwks> {
        Call::json(&self.0, Method::GET, "/v1/oauth/signing-keys", &[])
    }

    /// `POST /v1/oauth/revoke` - RFC 7009.
    ///
    /// Token de renovação **desinstala** o aplicativo; token de acesso encerra só
    /// aquela sessão.
    ///
    /// Rota: `POST /v1/oauth/revoke` (pública)
    #[inline]
    pub fn revoke(&self, body: &OAuthForm) -> Call<RawResponse> {
        let mut call = Call::raw(&self.0, Method::POST, "/v1/oauth/revoke", &[]).public();
        call.set_form(body);
        call
    }

    /// `POST /v1/iam/apps/clients/{client_id}/secrets` - emite um segredo novo.
    ///
    /// O segredo `fzcs_` volta uma única vez. O anterior segue valendo até 24 h
    /// depois do primeiro uso do novo; com 2 segredos vivos, a emissão é recusada.
    ///
    /// - `client_id`: `fzc_...`
    ///
    /// Rota: `POST /v1/iam/apps/clients/{client_id}/secrets`
    #[inline]
    pub fn rotate_client_secret(&self, client_id: &str) -> Call<AppClientIssuedSecretDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/iam/apps/clients/{client_id}/secrets",
            &[&client_id],
        )
    }

    /// `POST /v1/oauth/token` - troca o código (com PKCE) ou renova.
    ///
    /// `grant_type=authorization_code` pede `code`, `redirect_uri` e
    /// `code_verifier`; `grant_type=refresh_token` pede `refresh_token`. A
    /// renovação é rotativa: o token antigo vale mais 30 segundos e depois disso
    /// reusá-lo revoga a família inteira.
    ///
    /// Rota: `POST /v1/oauth/token` (pública)
    #[inline]
    pub fn token(&self, body: &OAuthForm) -> Call<OAuthTokenDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/oauth/token", &[]).public();
        call.set_form(body);
        call
    }

    /// `PATCH /v1/iam/apps/clients/{client_id}` - ajusta o cadastro.
    ///
    /// Campo ausente fica como está. Trocar endereços de volta, endereço de
    /// eventos ou escopos pede o segundo fator dos últimos 10 minutos.
    ///
    /// - `client_id`: `fzc_...`
    ///
    /// Rota: `PATCH /v1/iam/apps/clients/{client_id}`
    #[inline]
    pub fn update_client(&self, client_id: &str, body: &UpdateAppClientBody) -> Call<AppClientDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/iam/apps/clients/{client_id}",
            &[&client_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.cadastro`. Acesso: `fz.iam().cadastro()`.
#[derive(Debug, Clone)]
pub struct Cadastro(pub(crate) Ferrazio);

impl Cadastro {
    /// `POST /v1/persons/{person_id}/addresses` - adiciona um endereço a uma pessoa.
    ///
    /// Retorna `201 Created` com o `AddressRecord` criado. A API valida que o
    /// `person_id` pertence ao tenant da sessão antes de persistir.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/addresses`
    #[inline]
    pub fn add_address(
        &self,
        person_id: &str,
        body: &AddressAddBody,
    ) -> Call<PersonAddressRecordDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/addresses",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/persons/{person_id}/bank-accounts`: cadastra uma conta.
    ///
    /// O titular é sempre o CPF ou CNPJ do cadastro da pessoa. Exige step-up MFA: a
    /// conta é o destino do repasse de comissão.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/bank-accounts`
    #[inline]
    pub fn add_bank_account(
        &self,
        person_id: &str,
        body: &PersonBankAccountAddBody,
    ) -> Call<PersonBankAccount> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/bank-accounts",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/persons/{person_id}/emails` - adiciona um email a uma pessoa.
    ///
    /// Retorna `201 Created` com o `EmailRecord` criado. A API valida que o
    /// `person_id` pertence ao tenant da sessão antes de persistir.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/emails`
    #[inline]
    pub fn add_email(&self, person_id: &str, body: &EmailAddBody) -> Call<PersonEmailRecordDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/emails",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/persons/links`: liga uma pessoa a uma empresa.
    ///
    /// A empresa precisa ser pessoa jurídica e as duas pessoas do mesmo tenant. `custom_role_id` só vale com `role` igual a `custom`. O mesmo par empresa e membro com o mesmo papel não se repete.
    ///
    /// Rota: `POST /v1/persons/links`
    #[inline]
    pub fn add_link(&self, body: &PersonLinkAddBody) -> Call<PersonLink> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/persons/links", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/me/bank-accounts`: a própria pessoa cadastra uma conta.
    ///
    /// O titular é sempre o CPF ou CNPJ do cadastro da pessoa do usuário da
    /// sessão. Exige step-up MFA: a conta é o destino do repasse de comissão.
    ///
    /// Rota: `POST /v1/me/bank-accounts`
    #[inline]
    pub fn add_my_bank_account(&self, body: &PersonBankAccountAddBody) -> Call<PersonBankAccount> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/me/bank-accounts", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/persons/{person_id}/phones` - adiciona um telefone a uma pessoa.
    ///
    /// Retorna `201 Created` com o `PhoneRecord` criado. A API valida que o
    /// `person_id` pertence ao tenant da sessão antes de persistir.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/phones`
    #[inline]
    pub fn add_phone(&self, person_id: &str, body: &PhoneAddBody) -> Call<PersonPhoneRecordDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/phones",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/persons/{person_id}/pix-keys` - adiciona uma chave Pix à pessoa.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/pix-keys`
    #[inline]
    pub fn add_pix_key(
        &self,
        person_id: &str,
        body: &PixKeyAddBody,
    ) -> Call<PersonPixKeyRecordDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/pix-keys",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/persons` - cria uma nova pessoa no domínio de cadastro.
    ///
    /// Rota: `POST /v1/persons`
    #[inline]
    pub fn create(&self, body: &PersonCreateBody) -> ops::CadastroCreate {
        let mut call = Call::json(&self.0, Method::POST, "/v1/persons", &[]);
        call.set_json(body);
        ops::CadastroCreate(call)
    }

    /// `POST /v1/persons/link-roles`: cria um papel próprio.
    ///
    /// O nome é único no tenant e o tenant tem um teto de papéis próprios.
    ///
    /// Rota: `POST /v1/persons/link-roles`
    #[inline]
    pub fn create_role(&self, body: &PersonLinkRoleBody) -> Call<PersonLinkRole> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/persons/link-roles", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/persons/{person_id}` - remove (soft-delete) a pessoa.
    ///
    /// Retorna `204 No Content` em caso de sucesso.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `DELETE /v1/persons/{person_id}`
    #[inline]
    pub fn delete(&self, person_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/persons/{person_id}",
            &[&person_id],
        )
    }

    /// `DELETE /v1/persons/link-roles/{role_id}`: apaga um papel próprio sem uso.
    ///
    /// Recusa com `link_role_in_use` enquanto houver vínculo ativo com o papel: troque o papel desses vínculos antes.
    ///
    /// - `role_id`: ID do papel
    ///
    /// Rota: `DELETE /v1/persons/link-roles/{role_id}`
    #[inline]
    pub fn delete_role(&self, role_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/persons/link-roles/{role_id}",
            &[&role_id],
        )
    }

    /// `GET /v1/persons/by-document`: a pessoa da conta com aquele CPF ou CNPJ.
    ///
    /// **Obsoleta**: o documento na query string vai para log de
    /// acesso, de proxy e para o histórico do navegador. Use
    /// `POST /v1/persons/lookup`, que tem o mesmo comportamento e a mesma cerca
    /// com o documento no corpo. Fica enquanto o front a usa.
    ///
    /// Repassa o `FindPersonByDocument` do IAM, cercado pela organização da sessão
    /// : alcança a pessoa sem organização, a da organização da sessão
    /// e quem é membro dela; entre várias, a mais antiga. É a busca por CPF da
    /// admissão do RH, que reaproveita a pessoa em vez de duplicá-la.
    /// Retorna `200 OK` com a pessoa ou `404 Not Found` (envelope canônico)
    /// quando nada casa.
    ///
    /// Rota: `GET /v1/persons/by-document`
    #[deprecated(
        note = "O documento na query string vai para log de acesso, de proxy e para o historico do navegador. Use POST /v1/persons/lookup, com o documento no corpo."
    )]
    #[inline]
    pub fn find_by_document(&self, document: &str) -> Call<PersonSummaryDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/persons/by-document", &[]);
        call.set_query("document", &document);
        call
    }

    /// `GET /v1/persons/{person_id}/additional-data`: lê os dados adicionais.
    ///
    /// Retorna `200 OK` com `{ "additional_data": {... } }`. O objeto vem vazio
    /// quando a pessoa existe e nada foi preenchido.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/additional-data`
    #[inline]
    pub fn get_additional_data(&self, person_id: &str) -> Call<PersonAdditionalDataDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/additional-data",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/billing-profile`: lê o contato de cobrança e as etiquetas.
    ///
    /// Devolve o que está gravado na seção Financeiro da pessoa (campo nulo = usa
    /// o contato padrão) e as etiquetas. Para onde a cobrança vai de fato, já
    /// resolvido, sai na ficha (`GET /v1/persons/{id}/details`, `billing_contact`).
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/billing-profile`
    #[inline]
    pub fn get_billing_profile(&self, person_id: &str) -> Call<PersonBillingProfileDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/billing-profile",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/details` - cadastro completo numa só resposta.
    ///
    /// Encaminha para o RPC agregado `GetPersonDetails` do `iam` e devolve, em
    /// um único JSON, os dados básicos + detalhes PF/PJ + emails + telefones +
    /// endereços + chaves Pix. Substitui o fan-out de 5+ chamadas que o editor
    /// fazia ao abrir; reusa os mesmos serializadores dos sub-recursos.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/details`
    #[inline]
    pub fn get_details(&self, person_id: &str) -> Call<PersonDetailsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/details",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/individual-details` - lê os detalhes PF.
    ///
    /// Retorna `200 OK` com o JSON dos detalhes ou `404` se não houver detalhes
    /// cadastrados (a `Person` existe mas o upsert ainda não foi chamado).
    ///
    /// - `person_id`: ID da pessoa (tipo individual)
    ///
    /// Rota: `GET /v1/persons/{person_id}/individual-details`
    #[inline]
    pub fn get_individual(&self, person_id: &str) -> Call<PersonIndividualDetailsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/individual-details",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/legal-details` - lê os detalhes PJ.
    ///
    /// Retorna `200 OK` com o JSON dos detalhes ou `404` se não houver detalhes
    /// cadastrados (a `Person` existe mas o upsert ainda não foi chamado).
    ///
    /// - `person_id`: ID da pessoa (tipo legal)
    ///
    /// Rota: `GET /v1/persons/{person_id}/legal-details`
    #[inline]
    pub fn get_legal(&self, person_id: &str) -> Call<PersonLegalDetailsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/legal-details",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}` - obtém uma única pessoa pelo ID.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}`
    #[inline]
    pub fn get_one(&self, person_id: &str) -> Call<PersonSummaryDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/settings` - lê a configuração efetiva do escopo (default =
    /// documento único exigido).
    ///
    /// Leitura livre, sem exigir a permissão de gestão: qualquer sessão autenticada
    /// pode ver a regra vigente antes de tentar cadastrar alguém.
    ///
    /// Rota: `GET /v1/persons/settings`
    #[inline]
    pub fn get_settings(&self) -> ops::CadastroGetSettings {
        ops::CadastroGetSettings(Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/settings",
            &[],
        ))
    }

    /// `POST /v1/persons/import` - importa clientes e fornecedores de uma planilha.
    ///
    /// Colunas: `nome` (obrigatória), `documento`, `tipo` (PF/PJ), `email`,
    /// `telefone`, `codigo`; sinônimos comuns (`razao_social`, `cpf_cnpj`,
    /// `celular`) são aceitos. Com `dry_run`, só confere. Modelo e regras em.
    ///
    /// Rota: `POST /v1/persons/import`
    #[inline]
    pub fn import(&self, body: &SheetImportBody) -> Call<SheetImportReportDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/persons/import", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/persons/{person_id}/addresses` - lista todos os endereços da pessoa.
    ///
    /// Retorna `200 OK` com `{ "addresses": [...] }`. A listagem é isolada ao
    /// tenant da sessão - a API rejeita `person_id` de outro tenant.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/addresses`
    #[inline]
    pub fn list_addresses(&self, person_id: &str) -> Call<PersonAddressListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/addresses",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/bank-accounts`: as contas da pessoa.
    ///
    /// Só as ativas, com o número mascarado e sem o documento do titular.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/bank-accounts`
    #[inline]
    pub fn list_bank_accounts(&self, person_id: &str) -> Call<PersonBankAccountList> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/bank-accounts",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/duplicates` - pessoas que **parecem** ser a mesma.
    ///
    /// Dois critérios: mesmo documento (suspeita forte) e, entre quem não tem
    /// documento, mesmo e-mail principal (suspeita fraca). Nenhuma fusão sai daqui:
    /// a decisão é humana e por par.
    ///
    /// Rota: `GET /v1/persons/duplicates`
    #[inline]
    pub fn list_duplicates(&self) -> ops::CadastroListDuplicates {
        ops::CadastroListDuplicates(Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/duplicates",
            &[],
        ))
    }

    /// `GET /v1/persons/{person_id}/emails` - lista todos os emails da pessoa.
    ///
    /// Retorna `200 OK` com `{ "emails": [...] }`. Isolado ao tenant da sessão.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/emails`
    #[inline]
    pub fn list_emails(&self, person_id: &str) -> Call<PersonEmailListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/emails",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/links`: as pessoas da empresa, ou as empresas da pessoa.
    ///
    /// Lista os dois lados: quando a pessoa é empresa, os membros dela; quando é membro, as empresas a que pertence. Vínculos encerrados (`until` no passado) também vêm, para a tela mostrar o histórico.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/links`
    #[inline]
    pub fn list_links(&self, person_id: &str) -> Call<PersonLinkList> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/links",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/merges` - os apelidos desta pessoa.
    ///
    /// É a resposta à pergunta "quais ids são esta pessoa". Perguntar por um id
    /// **já fundido** responde pela sobrevivente, e o `person_id` do envelope diz
    /// qual pessoa respondeu.
    ///
    /// - `person_id`: ID da pessoa (pode ser um id já fundido)
    ///
    /// Rota: `GET /v1/persons/{person_id}/merges`
    #[inline]
    pub fn list_merges(&self, person_id: &str) -> Call<PersonAliasesDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/merges",
            &[&person_id],
        )
    }

    /// `GET /v1/me/bank-accounts`: as contas da própria pessoa.
    ///
    /// A pessoa é a do usuário da sessão, resolvida no IAM; o cliente não a
    /// escolhe. Não pede permissão no cadastro de pessoas: é onde quem recebe
    /// comissão confere a própria conta de recebimento.
    ///
    /// Rota: `GET /v1/me/bank-accounts`
    #[inline]
    pub fn list_my_bank_accounts(&self) -> Call<PersonBankAccountList> {
        Call::json(&self.0, Method::GET, "/v1/me/bank-accounts", &[])
    }

    /// `GET /v1/persons` - lista pessoas do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `{ "persons": [...], "next_page_token": "..." }`.
    /// `next_page_token` é vazio quando não há mais páginas. A API filtra
    /// pelo `tenant_id` da sessão e, com organização ativa, devolve as pessoas
    /// dela e as da conta inteira (sem org), nunca as de outra organização.
    ///
    /// Rota: `GET /v1/persons`
    #[inline]
    pub fn list_persons(&self) -> ops::CadastroListPersons {
        ops::CadastroListPersons(Call::json(&self.0, Method::GET, "/v1/persons", &[]))
    }

    /// `GET /v1/persons/{person_id}/phones` - lista todos os telefones da pessoa.
    ///
    /// Retorna `200 OK` com `{ "phones": [...] }`. Isolado ao tenant da sessão.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/phones`
    #[inline]
    pub fn list_phones(&self, person_id: &str) -> Call<PersonPhoneListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/phones",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/{person_id}/pix-keys` - lista as chaves Pix da pessoa.
    ///
    /// Retorna `200 OK` com `{ "pix_keys": [...] }`. A listagem é isolada ao tenant
    /// da sessão - a API rejeita `person_id` de outro tenant.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `GET /v1/persons/{person_id}/pix-keys`
    #[inline]
    pub fn list_pix_keys(&self, person_id: &str) -> Call<PersonPixKeyListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/{person_id}/pix-keys",
            &[&person_id],
        )
    }

    /// `GET /v1/persons/link-roles`: os papéis próprios do tenant.
    ///
    /// Só os papéis criados pelo tenant, com quantos vínculos ativos usam cada um. Os papéis de base (sócio, administrador, funcionário, prestador e contato) são fixos e não aparecem aqui.
    ///
    /// Rota: `GET /v1/persons/link-roles`
    #[inline]
    pub fn list_roles(&self) -> Call<PersonLinkRoleList> {
        Call::json(&self.0, Method::GET, "/v1/persons/link-roles", &[])
    }

    /// `POST /v1/persons/lookup`: a pessoa da conta com o CPF ou CNPJ do corpo.
    ///
    /// Mesmo comportamento e mesma cerca da `GET /v1/persons/by-document`
    /// (organização da sessão), com o documento fora da URL. É
    /// leitura: não cria nada, e repetir devolve o mesmo. Retorna `200 OK` com a
    /// pessoa ou `404 Not Found` (envelope canônico) quando nada casa.
    ///
    /// Rota: `POST /v1/persons/lookup`
    #[inline]
    pub fn lookup_by_document(&self, body: &PersonLookupBody) -> Call<PersonSummaryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/persons/lookup", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/persons/company-lookup/{cnpj}`: dados públicos de um CNPJ.
    ///
    /// Conveniência de formulário: a tela confere antes de gravar. Tem teto por
    /// usuário (o provedor é público e de terceiro).
    ///
    /// - `cnpj`: CNPJ sem máscara (14 posições)
    ///
    /// Rota: `GET /v1/persons/company-lookup/{cnpj}`
    #[inline]
    pub fn lookup_company(&self, cnpj: &str) -> Call<CompanyLookup> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/persons/company-lookup/{cnpj}",
            &[&cnpj],
        )
    }

    /// `POST /v1/persons/{person_id}/merges` - junta uma duplicata nesta pessoa.
    ///
    /// A duplicata ganha uma lápide: sai das buscas e das listagens e passa a
    /// apontar para quem ficou. **Nenhum id de pessoa é reescrito** em serviço
    /// nenhum; quem precisa do histórico completo lê `GET.../merges` e consulta
    /// pelos ids devolvidos.
    ///
    /// Repetir a mesma fusão devolve o mesmo resultado: clique duplo não é erro.
    ///
    /// - `person_id`: A pessoa que FICA (sobrevivente)
    ///
    /// Rota: `POST /v1/persons/{person_id}/merges`
    #[inline]
    pub fn merge(&self, person_id: &str, body: &PersonMergeBody) -> Call<PersonMergeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/merges",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/addresses/{address_id}` - remove um endereço pelo ID direto.
    ///
    /// Retorna `204 No Content` em caso de sucesso. A API valida que o endereço
    /// pertence ao tenant da sessão; IDs de outros tenants resultam em `404`.
    ///
    /// - `address_id`: ID do endereço
    ///
    /// Rota: `DELETE /v1/addresses/{address_id}`
    #[inline]
    pub fn remove_address(&self, address_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/addresses/{address_id}",
            &[&address_id],
        )
    }

    /// `DELETE /v1/persons/{person_id}/bank-accounts/{bank_account_id}`: apaga uma conta.
    ///
    /// Se era a padrão, a mais antiga que sobrou vira padrão. Exige step-up MFA.
    ///
    /// - `person_id`: ID da pessoa
    /// - `bank_account_id`: ID da conta
    ///
    /// Rota: `DELETE /v1/persons/{person_id}/bank-accounts/{bank_account_id}`
    #[inline]
    pub fn remove_bank_account(&self, person_id: &str, bank_account_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/persons/{person_id}/bank-accounts/{bank_account_id}",
            &[&person_id, &bank_account_id],
        )
    }

    /// `DELETE /v1/emails/{email_id}` - remove um email pelo ID direto.
    ///
    /// Retorna `204 No Content` em caso de sucesso. A API valida isolamento
    /// de tenant; IDs de outros tenants resultam em `404`.
    ///
    /// - `email_id`: ID do email
    ///
    /// Rota: `DELETE /v1/emails/{email_id}`
    #[inline]
    pub fn remove_email(&self, email_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/emails/{email_id}",
            &[&email_id],
        )
    }

    /// `DELETE /v1/persons/links/{link_id}`: desfaz o vínculo. As pessoas ficam.
    ///
    /// Apaga só a ligação: o cadastro das duas pessoas continua como estava.
    ///
    /// - `link_id`: ID do vínculo
    ///
    /// Rota: `DELETE /v1/persons/links/{link_id}`
    #[inline]
    pub fn remove_link(&self, link_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/persons/links/{link_id}",
            &[&link_id],
        )
    }

    /// `DELETE /v1/me/bank-accounts/{bank_account_id}`: apaga uma conta própria.
    ///
    /// Só alcança conta da pessoa do usuário da sessão; a de outra pessoa dá 404.
    /// Exige step-up MFA.
    ///
    /// - `bank_account_id`: ID da conta
    ///
    /// Rota: `DELETE /v1/me/bank-accounts/{bank_account_id}`
    #[inline]
    pub fn remove_my_bank_account(&self, bank_account_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/me/bank-accounts/{bank_account_id}",
            &[&bank_account_id],
        )
    }

    /// `DELETE /v1/phones/{phone_id}` - remove um telefone pelo ID direto.
    ///
    /// Retorna `204 No Content` em caso de sucesso. A API valida isolamento
    /// de tenant; IDs de outros tenants resultam em `404`.
    ///
    /// - `phone_id`: ID do telefone
    ///
    /// Rota: `DELETE /v1/phones/{phone_id}`
    #[inline]
    pub fn remove_phone(&self, phone_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/phones/{phone_id}",
            &[&phone_id],
        )
    }

    /// `DELETE /v1/pix-keys/{pix_key_id}` - remove uma chave Pix pelo ID direto.
    ///
    /// Retorna `204 No Content`. A API valida isolamento de tenant; IDs de
    /// outros tenants resultam em `404`.
    ///
    /// - `pix_key_id`: ID da chave Pix
    ///
    /// Rota: `DELETE /v1/pix-keys/{pix_key_id}`
    #[inline]
    pub fn remove_pix_key(&self, pix_key_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/pix-keys/{pix_key_id}",
            &[&pix_key_id],
        )
    }

    /// `PATCH /v1/persons/link-roles/{role_id}`: renomeia um papel próprio.
    ///
    /// Os vínculos que usam o papel passam a mostrar o nome novo.
    ///
    /// - `role_id`: ID do papel
    ///
    /// Rota: `PATCH /v1/persons/link-roles/{role_id}`
    #[inline]
    pub fn rename_role(&self, role_id: &str, body: &PersonLinkRoleBody) -> Call<PersonLinkRole> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/persons/link-roles/{role_id}",
            &[&role_id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/persons/emails`: os e-mails das pessoas do cadastro (clientes,
    /// fornecedores, colaboradores) que começam pelo prefixo.
    ///
    /// É a sugestão do "Para" da caixa de e-mail: a tela pede uma
    /// vez com as primeiras letras e filtra o resto sozinha. Mesma cerca da
    /// listagem de pessoas: o tenant da sessão e, com organização ativa, as
    /// pessoas dela mais as do tenant. Retorna `200 OK` com
    /// `{ "items": [...], "truncated": bool }`.
    ///
    /// Rota: `GET /v1/persons/emails`
    #[inline]
    pub fn search(&self, prefix: &str) -> ops::CadastroSearch {
        let mut call = Call::json(&self.0, Method::GET, "/v1/persons/emails", &[]);
        call.set_query("prefix", &prefix);
        ops::CadastroSearch(call)
    }

    /// `PUT /v1/persons/{person_id}/additional-data`: substitui os dados adicionais.
    ///
    /// Retorna `204 No Content` em caso de sucesso. A API valida que a pessoa
    /// pertence ao tenant da sessão e que o objeto cabe nos limites.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `PUT /v1/persons/{person_id}/additional-data`
    #[inline]
    pub fn set_additional_data(
        &self,
        person_id: &str,
        body: &PersonAdditionalDataBody,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/persons/{person_id}/additional-data",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/persons/{person_id}/billing-contact`: grava o e-mail e o WhatsApp de cobrança.
    ///
    /// São eles que recebem boleto, link de pagamento e nota fiscal. Campo vazio
    /// ou omitido volta ao contato padrão da pessoa. O e-mail é gravado em
    /// minúsculas; o WhatsApp só com dígitos e com o país (55 quando o número tem
    /// DDD e vem sem `+`).
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `PUT /v1/persons/{person_id}/billing-contact`
    #[inline]
    pub fn set_billing_contact(
        &self,
        person_id: &str,
        body: &BillingContactBody,
    ) -> Call<PersonBillingProfileDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/persons/{person_id}/billing-contact",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/persons/{person_id}/bank-accounts/{bank_account_id}/default`: escolhe a conta de liquidação.
    ///
    /// A conta padrão é para onde o repasse de comissão é liquidado. Exige step-up
    /// MFA.
    ///
    /// - `person_id`: ID da pessoa
    /// - `bank_account_id`: ID da conta
    ///
    /// Rota: `PUT /v1/persons/{person_id}/bank-accounts/{bank_account_id}/default`
    #[inline]
    pub fn set_default_bank_account(
        &self,
        person_id: &str,
        bank_account_id: &str,
    ) -> Call<PersonBankAccount> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/persons/{person_id}/bank-accounts/{bank_account_id}/default",
            &[&person_id, &bank_account_id],
        )
    }

    /// `PUT /v1/pix-keys/{pix_key_id}/main` - define a chave como principal da pessoa.
    ///
    /// Retorna `204 No Content`. A API rebaixa a chave principal anterior (se
    /// houver) e valida que a chave pertence ao tenant da sessão.
    ///
    /// - `pix_key_id`: ID da chave Pix
    ///
    /// Rota: `PUT /v1/pix-keys/{pix_key_id}/main`
    #[inline]
    pub fn set_main(&self, pix_key_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::PUT,
            "/v1/pix-keys/{pix_key_id}/main",
            &[&pix_key_id],
        )
    }

    /// `PUT /v1/me/bank-accounts/{bank_account_id}/default`: escolhe a conta de liquidação.
    ///
    /// A conta padrão é para onde o repasse de comissão é liquidado. Só alcança
    /// conta da pessoa do usuário da sessão. Exige step-up MFA.
    ///
    /// - `bank_account_id`: ID da conta
    ///
    /// Rota: `PUT /v1/me/bank-accounts/{bank_account_id}/default`
    #[inline]
    pub fn set_my_default_bank_account(&self, bank_account_id: &str) -> Call<PersonBankAccount> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/me/bank-accounts/{bank_account_id}/default",
            &[&bank_account_id],
        )
    }

    /// `PUT /v1/persons/settings` - define (upsert) a configuração no escopo
    /// exato. Requer a permissão RBAC `iam.configuracoes.cadastro.manage`
    /// (aplicada no `iam` → 403).
    ///
    /// A organização corrente sobrepõe o tenant: configurar aqui logado numa
    /// organização não muda o padrão do tenant, só cria (ou substitui) a exceção
    /// desta organização.
    ///
    /// Rota: `PUT /v1/persons/settings`
    #[inline]
    pub fn set_settings(&self, body: &SetSettingsBody) -> Call<PersonSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/persons/settings", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/persons/{person_id}/tags`: substitui as etiquetas da pessoa.
    ///
    /// A lista inteira substitui a anterior (`[]` limpa). Caixa e espaços
    /// repetidos são normalizados e a repetição sai; a lista de pessoas filtra
    /// por etiqueta com `?tag=`.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `PUT /v1/persons/{person_id}/tags`
    #[inline]
    pub fn set_tags(
        &self,
        person_id: &str,
        body: &PersonTagsBody,
    ) -> Call<PersonBillingProfileDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/persons/{person_id}/tags",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/persons/{person_id}/merges/{duplicate_person_id}` - desfaz.
    ///
    /// Mesma permissão de juntar (`person.merge`): separar nunca pode ser mais
    /// difícil que juntar. O par é conferido no serviço, então um pedido vindo de
    /// uma tela velha é recusado em vez de desfazer a fusão errada.
    ///
    /// - `person_id`: A pessoa que ficou (sobrevivente)
    /// - `duplicate_person_id`: O apelido a separar
    ///
    /// Rota: `DELETE /v1/persons/{person_id}/merges/{duplicate_person_id}`
    #[inline]
    pub fn unmerge(&self, person_id: &str, duplicate_person_id: &str) -> Call<PersonSummaryDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/persons/{person_id}/merges/{duplicate_person_id}",
            &[&person_id, &duplicate_person_id],
        )
    }

    /// `PATCH /v1/addresses/{address_id}` - substitui os campos de um endereço.
    ///
    /// - `address_id`: ID do endereço
    ///
    /// Rota: `PATCH /v1/addresses/{address_id}`
    #[inline]
    pub fn update_address(&self, address_id: &str, body: &AddressUpdateBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PATCH,
            "/v1/addresses/{address_id}",
            &[&address_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/emails/{email_id}` - atualiza o flag `is_main` de um email.
    ///
    /// Retorna `204 No Content` em caso de sucesso. A API valida que o
    /// `email_id` pertence ao tenant da sessão.
    ///
    /// - `email_id`: ID do email
    ///
    /// Rota: `PATCH /v1/emails/{email_id}`
    #[inline]
    pub fn update_email(&self, email_id: &str, body: &EmailUpdateBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PATCH,
            "/v1/emails/{email_id}",
            &[&email_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/persons/links/{link_id}`: troca papel, participação, período e nota.
    ///
    /// As duas pessoas do vínculo não mudam: para trocar a empresa ou o membro, desfaça o vínculo e crie outro.
    ///
    /// - `link_id`: ID do vínculo
    ///
    /// Rota: `PATCH /v1/persons/links/{link_id}`
    #[inline]
    pub fn update_link(&self, link_id: &str, body: &PersonLinkUpdateBody) -> Call<PersonLink> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/persons/links/{link_id}",
            &[&link_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/persons/{person_id}`: atualiza o nome de exibição e o documento da pessoa.
    ///
    /// Retorna `204 No Content` em caso de sucesso. Documento de outra pessoa viva
    /// do mesmo escopo dá 409, como na criação. A API valida que a pessoa
    /// pertence ao tenant da sessão antes de aplicar a modificação, e que a
    /// organização da sessão pode editá-la (#82): a ficha da conta só
    /// pela raiz (403 `tenant_scope_root_only`), a de uma organização só por ela
    /// (404 para as outras). `document` omitido mantém o gravado; `""` limpa.
    ///
    /// - `person_id`: ID da pessoa
    ///
    /// Rota: `PATCH /v1/persons/{person_id}`
    #[inline]
    pub fn update_person(&self, person_id: &str, body: &PersonUpdateBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PATCH,
            "/v1/persons/{person_id}",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/phones/{phone_id}` - substitui os campos de um telefone.
    ///
    /// Retorna `204 No Content` em caso de sucesso. A API valida que o
    /// `phone_id` pertence ao tenant da sessão.
    ///
    /// - `phone_id`: ID do telefone
    ///
    /// Rota: `PATCH /v1/phones/{phone_id}`
    #[inline]
    pub fn update_phone(&self, phone_id: &str, body: &PhoneUpdateBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PATCH,
            "/v1/phones/{phone_id}",
            &[&phone_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/persons/{person_id}/individual-details` - upsert dos detalhes PF.
    ///
    /// Cria os detalhes se não existirem; substitui todos os campos se já existirem.
    /// Retorna `204 No Content` em caso de sucesso. A API valida que o
    /// `person_id` é do tipo `"individual"` e pertence ao tenant da sessão.
    ///
    /// - `person_id`: ID da pessoa (tipo individual)
    ///
    /// Rota: `PUT /v1/persons/{person_id}/individual-details`
    #[inline]
    pub fn upsert_individual(&self, person_id: &str, body: &PersonIndividualBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/persons/{person_id}/individual-details",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/persons/{person_id}/legal-details` - upsert dos detalhes PJ.
    ///
    /// Cria os detalhes se não existirem; substitui todos os campos se já existirem.
    /// Retorna `204 No Content` em caso de sucesso. A API valida que o
    /// `person_id` é do tipo `"legal"` e pertence ao tenant da sessão.
    ///
    /// - `person_id`: ID da pessoa (tipo legal)
    ///
    /// Rota: `PUT /v1/persons/{person_id}/legal-details`
    #[inline]
    pub fn upsert_legal(&self, person_id: &str, body: &PersonLegalBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/persons/{person_id}/legal-details",
            &[&person_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.cash_operator`. Acesso: `fz.iam().cash_operator()`.
#[derive(Debug, Clone)]
pub struct CashOperator(pub(crate) Ferrazio);

impl CashOperator {
    /// Confere o aval do supervisor.
    ///
    /// A tela confere antes de seguir; a venda e o movimento conferem de novo no
    /// servidor. Cada erro conta para a trava do supervisor.
    ///
    /// Rota: `POST /v1/sales/cash-register/supervisor-check`
    #[inline]
    pub fn check_supervisor_pin(&self, body: &SupervisorCheckBody) -> Call<SupervisorCheckDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/cash-register/supervisor-check",
            &[],
        );
        call.set_json(body);
        call
    }

    /// O operador de caixa de um membro.
    ///
    /// Só membros da organização de quem chama; precisa de `member.read`.
    ///
    /// - `member_id`: Membro da organização (Snowflake)
    ///
    /// Rota: `GET /v1/members/{member_id}/cash-operator`
    #[inline]
    pub fn get_member_cash_operator(&self, member_id: &str) -> Call<CashOperatorDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/members/{member_id}/cash-operator",
            &[&member_id],
        )
    }

    /// O próprio operador de caixa.
    ///
    /// Código, trava e se já tem PIN. O hash do PIN nunca sai do IAM.
    ///
    /// Rota: `GET /v1/me/cash-operator`
    #[inline]
    pub fn get_my_cash_operator(&self) -> Call<CashOperatorDto> {
        Call::json(&self.0, Method::GET, "/v1/me/cash-operator", &[])
    }

    /// Define ou troca o próprio PIN do caixa.
    ///
    /// Pede a senha da conta. O PIN tem 8 dígitos e nunca vai para log. Só a
    /// pessoa num login dela troca: chave de API recebem 403.
    ///
    /// Rota: `PUT /v1/me/cash-operator/pin`
    #[inline]
    pub fn set_my_cash_pin(&self, body: &SetMyCashPinBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::PUT, "/v1/me/cash-operator/pin", &[]);
        call.set_json(body);
        call
    }

    /// Muda o código de operador ou destrava o PIN.
    ///
    /// Precisa de `member.update`. O código é único no tenant.
    ///
    /// - `member_id`: Membro da organização (Snowflake)
    ///
    /// Rota: `PATCH /v1/members/{member_id}/cash-operator`
    #[inline]
    pub fn update_member_cash_operator(
        &self,
        member_id: &str,
        body: &UpdateMemberCashOperatorBody,
    ) -> Call<CashOperatorDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/members/{member_id}/cash-operator",
            &[&member_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.domains`. Acesso: `fz.iam().domains()`.
#[derive(Debug, Clone)]
pub struct Domains(pub(crate) Ferrazio);

impl Domains {
    /// `GET /v1/iam/domains` - lista os domínios próprios de login do tenant.
    ///
    /// Cada item traz o registro TXT a publicar e o resultado da última consulta,
    /// que é o que o painel precisa para guiar quem configura o DNS.
    ///
    /// Rota: `GET /v1/iam/domains`
    #[inline]
    pub fn list(&self) -> ops::DomainsList {
        ops::DomainsList(Call::json(&self.0, Method::GET, "/v1/iam/domains", &[]))
    }

    /// `POST /v1/iam/domains` - cadastra um domínio próprio de login.
    ///
    /// O cadastro nasce pendente, com um token novo para o TXT. Cadastrar de novo
    /// um domínio vivo devolve o mesmo cadastro, com o mesmo token: o cliente que
    /// repete o pedido não invalida o registro que já publicou.
    ///
    /// Rota: `POST /v1/iam/domains`
    #[inline]
    pub fn register(&self, body: &RegisterIamDomainBody) -> Call<IamDomainDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/domains", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/iam/domains/{id}` - revoga o domínio.
    ///
    /// A linha fica (histórico e trilha); o domínio deixa de identificar o tenant
    /// e pode ser cadastrado de novo, com outro token.
    ///
    /// - `id`: ID Snowflake do domínio
    ///
    /// Rota: `DELETE /v1/iam/domains/{id}`
    #[inline]
    pub fn revoke(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/iam/domains/{id}", &[&id])
    }

    /// `PUT /v1/iam/domains/login-domain-only` - entrada só pelo domínio próprio.
    ///
    /// Ligada, o hub não abre sessão nesse tenant: a conta aparece na escolha de
    /// empresa só como link para o domínio. Se o domínio cair depois, o hub volta
    /// a aceitar sozinho, para ninguém ficar sem porta.
    ///
    /// Rota: `PUT /v1/iam/domains/login-domain-only`
    #[inline]
    pub fn set_login_domain_only(&self, body: &LoginDomainOnlyBody) -> Call<LoginDomainOnlyDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/iam/domains/login-domain-only",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/iam/domains/{id}/primary` - marca o domínio como primário.
    ///
    /// Só domínio verificado e vivo pode ser primário. A troca é atômica: o
    /// tenant nunca fica com dois primários.
    ///
    /// - `id`: ID Snowflake do domínio
    ///
    /// Rota: `POST /v1/iam/domains/{id}/primary`
    #[inline]
    pub fn set_primary(&self, id: &str) -> Call<IamDomainDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/iam/domains/{id}/primary",
            &[&id],
        )
    }

    /// `POST /v1/iam/domains/{id}/verify` - consulta o TXT do desafio agora.
    ///
    /// Não achar o registro **não** é erro: a resposta é 200 com `outcome`
    /// dizendo o que aconteceu e `found` com o que está publicado. Consulta que
    /// falha nunca rebaixa um domínio já verificado.
    ///
    /// - `id`: ID Snowflake do domínio
    ///
    /// Rota: `POST /v1/iam/domains/{id}/verify`
    #[inline]
    pub fn verify(&self, id: &str) -> Call<IamDomainVerifyDto> {
        Call::json(&self.0, Method::POST, "/v1/iam/domains/{id}/verify", &[&id])
    }
}

/// Rotas de `iam.fiscal`. Acesso: `fz.iam().fiscal()`.
#[derive(Debug, Clone)]
pub struct Fiscal(pub(crate) Ferrazio);

impl Fiscal {
    /// `GET /v1/fiscal-period-policy` - lê a política do escopo (default = sem janela).
    ///
    /// Lê a política de período fiscal do escopo: até quando lançamento retroativo é
    /// aceito.
    ///
    /// O default é **sem janela**, ou seja sem trava. Quem lança precisa saber se o mês
    /// está aberto antes de tentar, e é por isso que a leitura não exige a permissão de
    /// gestão que a escrita exige.
    ///
    /// Rota: `GET /v1/fiscal-period-policy`
    #[inline]
    pub fn get_policy(&self) -> ops::FiscalGetPolicy {
        ops::FiscalGetPolicy(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal-period-policy",
            &[],
        ))
    }

    /// `PUT /v1/fiscal-period-policy` - define (upsert) a política. Requer a
    /// permissão RBAC `pay.periodos-fiscais.politica.manage` (aplicada no `iam` → 403).
    ///
    /// Define a política de período fiscal do escopo, criando ou substituindo.
    ///
    /// Fechar período é decisão contábil com efeito sobre todo mundo que lança, e por
    /// isso a escrita é protegida por permissão própria, separada da leitura.
    ///
    /// Rota: `PUT /v1/fiscal-period-policy`
    #[inline]
    pub fn set_policy(&self, body: &SetFiscalPeriodPolicyBody) -> Call<IamFiscalPeriodPolicyDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/fiscal-period-policy", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.groups`. Acesso: `fz.iam().groups()`.
#[derive(Debug, Clone)]
pub struct Groups(pub(crate) Ferrazio);

impl Groups {
    /// `POST /v1/groups/{group_id}/members` (`group.update`).
    ///
    /// Idempotente: pôr de novo quem já está devolve 204. A pessoa precisa ser da mesma organização.
    ///
    /// - `group_id`: Id do grupo
    ///
    /// Rota: `POST /v1/groups/{group_id}/members`
    #[inline]
    pub fn group_add_member(&self, group_id: &str, body: &AddMemberBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/groups/{group_id}/members",
            &[&group_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/groups`: cria um grupo (`group.create`).
    ///
    /// O grupo reúne pessoas de uma área (unidade) com um cargo base. O cargo base soma as permissões dele às de cada pessoa do grupo, e a área do grupo entra no alcance delas.
    ///
    /// Rota: `POST /v1/groups`
    #[inline]
    pub fn group_create(&self, body: &CreateGroupBody) -> Call<IamGroupSummaryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/groups", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/groups/{group_id}` (`group.delete`).
    ///
    /// Recusa com 422 quando o grupo ainda tem time vivo: apague ou mova os times antes.
    ///
    /// - `group_id`: Id do grupo
    ///
    /// Rota: `DELETE /v1/groups/{group_id}`
    #[inline]
    pub fn group_delete(&self, group_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/groups/{group_id}",
            &[&group_id],
        )
    }

    /// `GET /v1/groups/{group_id}` (`group.read`).
    ///
    /// Devolve o grupo com a área, o cargo base e as contagens. Um time com o mesmo id responde 404.
    ///
    /// - `group_id`: Id do grupo
    ///
    /// Rota: `GET /v1/groups/{group_id}`
    #[inline]
    pub fn group_get(&self, group_id: &str) -> Call<IamGroupSummaryDto> {
        Call::json(&self.0, Method::GET, "/v1/groups/{group_id}", &[&group_id])
    }

    /// `GET /v1/groups`: grupos da organização, por id (`group.read`).
    ///
    /// Página por id crescente. Só grupos: os times ficam em `/v1/teams`.
    ///
    /// Rota: `GET /v1/groups`
    #[inline]
    pub fn group_list(&self, organization_id: &str) -> ops::GroupsGroupList {
        let mut call = Call::json(&self.0, Method::GET, "/v1/groups", &[]);
        call.set_query("organization_id", &organization_id);
        ops::GroupsGroupList(call)
    }

    /// `GET /v1/groups/{group_id}/members` (`group.read`).
    ///
    /// Página de pessoas do grupo, com o nome de cada uma.
    ///
    /// - `group_id`: Id do grupo
    ///
    /// Rota: `GET /v1/groups/{group_id}/members`
    #[inline]
    pub fn group_members(&self, group_id: &str) -> ops::GroupsGroupMembers {
        ops::GroupsGroupMembers(Call::json(
            &self.0,
            Method::GET,
            "/v1/groups/{group_id}/members",
            &[&group_id],
        ))
    }

    /// `DELETE /v1/groups/{group_id}/members/{member_id}` (`group.update`).
    ///
    /// Idempotente: tirar quem não está devolve 204.
    ///
    /// - `group_id`: Id do grupo
    /// - `member_id`: Vínculo da pessoa
    ///
    /// Rota: `DELETE /v1/groups/{group_id}/members/{member_id}`
    #[inline]
    pub fn group_remove_member(&self, group_id: &str, member_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/groups/{group_id}/members/{member_id}",
            &[&group_id, &member_id],
        )
    }

    /// `PATCH /v1/groups/{group_id}` (`group.update`).
    ///
    /// Troca nome, descrição, área ou cargo base. Mandar `role_id` vazio tira o cargo base; a mudança vale para o acesso das pessoas na próxima leitura.
    ///
    /// - `group_id`: Id do grupo
    ///
    /// Rota: `PATCH /v1/groups/{group_id}`
    #[inline]
    pub fn group_update(&self, group_id: &str, body: &UpdateGroupBody) -> Call<IamGroupSummaryDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/groups/{group_id}",
            &[&group_id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/members/{member_id}/access`: o acesso efetivo de uma pessoa (`member.read`).
    ///
    /// O que a pessoa pode fazer, de onde veio cada permissão (cargo, grupo, time)
    /// e as unidades que ela alcança.
    ///
    /// - `member_id`: Vínculo da pessoa
    ///
    /// Rota: `GET /v1/members/{member_id}/access`
    #[inline]
    pub fn member_access(&self, member_id: &str) -> Call<IamMemberAccessDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/members/{member_id}/access",
            &[&member_id],
        )
    }
}

/// Rotas de `iam.idps`. Acesso: `fz.iam().idps()`.
#[derive(Debug, Clone)]
pub struct Idps(pub(crate) Ferrazio);

impl Idps {
    /// `POST /v1/iam/idps` - cadastra um IdP OIDC.
    ///
    /// O cadastro liga a referência do segredo à ferramenta `iam` no cofre. Se o
    /// dono do cofre ainda precisa aprovar, a resposta vem com
    /// `vault_pending = true` e o login pelo IdP só funciona depois da aprovação.
    ///
    /// Rota: `POST /v1/iam/idps`
    #[inline]
    pub fn create(&self, body: &IdpBody) -> Call<IamIdpDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/idps", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/iam/sso-policy` - regra "só SSO" e cargo da criação na hora.
    ///
    /// Tenant que nunca gravou a regra recebe tudo desligado: login local liberado
    /// e sem criação de conta na hora pelo IdP.
    ///
    /// Rota: `GET /v1/iam/sso-policy`
    #[inline]
    pub fn get_policy(&self) -> Call<IamSsoPolicyDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/sso-policy", &[])
    }

    /// `GET /v1/iam/idps` - lista os IdPs OIDC do tenant.
    ///
    /// Cada item traz emissor, client id, domínios de e-mail, claims e o estado do
    /// vínculo no cofre; o segredo do cliente nunca sai do `iam`.
    ///
    /// Rota: `GET /v1/iam/idps`
    #[inline]
    pub fn list(&self) -> Call<IamIdpListDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/idps", &[])
    }

    /// `DELETE /v1/iam/idps/{id}` - remove o IdP e desfaz o vínculo no cofre.
    ///
    /// Contas já criadas por ele continuam; só a entrada pelo IdP some.
    ///
    /// - `id`: ID Snowflake do IdP
    ///
    /// Rota: `DELETE /v1/iam/idps/{id}`
    #[inline]
    pub fn remove(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/iam/idps/{id}", &[&id])
    }

    /// `PUT /v1/iam/sso-policy` - grava a regra de entrada pelo IdP do tenant.
    ///
    /// Com "só SSO" ligado, senha, passkey e login social da equipe respondem
    /// `412 sso required`; quem ligou a regra segue entrando com senha, para o
    /// tenant não ficar trancado se o IdP cair. Com cargo definido, quem entra
    /// pelo IdP sem conta no tenant ganha conta e esse cargo na hora.
    ///
    /// Rota: `PUT /v1/iam/sso-policy`
    #[inline]
    pub fn set_policy(&self, body: &SsoPolicyBody) -> Call<IamSsoPolicyDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/iam/sso-policy", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/iam/idps/{id}` - altera um IdP.
    ///
    /// Trocar o cofre ou a referência do segredo refaz o vínculo no cofre, com a
    /// mesma regra de aprovação do cadastro.
    ///
    /// - `id`: ID Snowflake do IdP
    ///
    /// Rota: `PUT /v1/iam/idps/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &IdpBody) -> Call<IamIdpDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/iam/idps/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.locations`. Acesso: `fz.iam().locations()`.
#[derive(Debug, Clone)]
pub struct Locations(pub(crate) Ferrazio);

impl Locations {
    /// `GET /v1/locations/states/{state}/cities` - municípios da UF, por nome.
    ///
    /// Retorna `200 OK` com `{ "cities": [{ "name", "ibge_code" }] }`. O `ibge_code`
    /// é o `cMun` que a NF-e exige; vem **vazio** fora do Brasil.
    ///
    /// UF inexistente devolve `200` com lista vazia, não `404`: é catálogo de
    /// referência, e a UF vem de um `<select>` alimentado pela rota irmã.
    ///
    /// - `state`: Sigla da UF (ex.: PR)
    ///
    /// Rota: `GET /v1/locations/states/{state}/cities`
    #[inline]
    pub fn list_cities(&self, state: &str) -> ops::LocationsListCities {
        ops::LocationsListCities(Call::json(
            &self.0,
            Method::GET,
            "/v1/locations/states/{state}/cities",
            &[&state],
        ))
    }

    /// `GET /v1/locations/states` - estados/UFs, ordenados por sigla.
    ///
    /// Retorna `200 OK` com `{ "states": [{ "acronym", "name", "code" }] }`. O
    /// `code` é o código IBGE do estado (2 dígitos) no Brasil e vem **vazio** nos
    /// demais países, que não têm IBGE.
    ///
    /// Rota: `GET /v1/locations/states`
    #[inline]
    pub fn list_states(&self) -> ops::LocationsListStates {
        ops::LocationsListStates(Call::json(
            &self.0,
            Method::GET,
            "/v1/locations/states",
            &[],
        ))
    }

    /// `GET /v1/locations/postal-code/{code}`: endereço de um código postal.
    ///
    /// Conveniência de formulário: preenche logradouro, bairro, município e UF a
    /// partir do CEP. **Nunca é requisito**: `503` aqui não impede ninguém de
    /// digitar o endereço inteiro à mão, e é por isso que a tela trata a falha como
    /// aviso, não como erro.
    ///
    /// A máscara é aceita (`01001-000` e `01001000` são o mesmo pedido): quem
    /// digita vê a máscara, e obrigar a tela a tirá-la antes de perguntar seria
    /// espalhar a regra do formato por dois lugares.
    ///
    /// - `code`: Código postal; no Brasil o CEP, com ou sem máscara
    ///
    /// Rota: `GET /v1/locations/postal-code/{code}`
    #[inline]
    pub fn lookup_postal_code(&self, code: &str) -> ops::LocationsLookupPostalCode {
        ops::LocationsLookupPostalCode(Call::json(
            &self.0,
            Method::GET,
            "/v1/locations/postal-code/{code}",
            &[&code],
        ))
    }
}

/// Rotas de `iam.members`. Acesso: `fz.iam().members()`.
#[derive(Debug, Clone)]
pub struct Members(pub(crate) Ferrazio);

impl Members {
    /// `POST /v1/members/{member_id}/roles` - atribui um role ao membro.
    ///
    /// Retorna `204 No Content`. Idempotente: atribuir o mesmo role duas vezes
    /// não gera erro. A API valida que o role pertence ao mesmo tenant.
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `POST /v1/members/{member_id}/roles`
    #[inline]
    pub fn assign_role(&self, member_id: &str, body: &MemberRoleBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/members/{member_id}/roles",
            &[&member_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/members/{member_id}/units` - associa o membro a uma unidade.
    ///
    /// Retorna `204 No Content`. A unidade deve pertencer à organização do membro.
    /// Idempotente: associar o mesmo par duas vezes não gera erro.
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `POST /v1/members/{member_id}/units`
    #[inline]
    pub fn assign_unit(&self, member_id: &str, body: &MemberUnitBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/members/{member_id}/units",
            &[&member_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/members` - cria um membership (Person ↔ Organization).
    ///
    /// Retorna `201 Created` com o `MemberSummary` criado. A API valida que
    /// `organization_id` e `person_id` pertencem ao tenant da sessão e que a ficha
    /// da pessoa está no alcance da organização: a organização filha
    /// só vincula a ficha dela ou a de escopo da conta; a raiz vincula qualquer uma.
    ///
    /// Rota: `POST /v1/members`
    #[inline]
    pub fn create(&self, body: &MemberCreateBody) -> Call<IamMemberDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/members", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/members/{member_id}` - remove o vínculo de membership.
    ///
    /// Retorna `204 No Content`. Cascade de roles e unidades do membro é aplicado
    /// pela API. Isolamento de tenant garantido pela API.
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `DELETE /v1/members/{member_id}`
    #[inline]
    pub fn delete(&self, member_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/members/{member_id}",
            &[&member_id],
        )
    }

    /// Apaga uma preferência da conta.
    ///
    /// Remove a chave do usuário da sessão. Idempotente: apagar uma chave que não
    /// existe também responde 204.
    ///
    /// - `key`: Chave no formato `^[a-z][a-z0-9_.-]{0,63}$`
    ///
    /// Rota: `DELETE /v1/me/preferences/{key}`
    #[inline]
    pub fn delete_preference(&self, key: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/me/preferences/{key}", &[&key])
    }

    /// `GET /v1/members/{member_id}` - obtém um membro por ID.
    ///
    /// Retorna `200 OK` ou `404` (incluindo quando pertence a outro tenant).
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `GET /v1/members/{member_id}`
    #[inline]
    pub fn get_one(&self, member_id: &str) -> Call<IamMemberDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/members/{member_id}",
            &[&member_id],
        )
    }

    /// Lê preferências da conta.
    ///
    /// Devolve as preferências pedidas em `keys` (de 1 a 20, separadas por
    /// vírgula) que o usuário da sessão já gravou, na ordem pedida. Vale em
    /// qualquer organização da sessão; não exige permissão.
    ///
    /// Rota: `GET /v1/me/preferences`
    #[inline]
    pub fn get_preferences(&self) -> ops::MembersGetPreferences {
        ops::MembersGetPreferences(Call::json(&self.0, Method::GET, "/v1/me/preferences", &[]))
    }

    /// Convida a pessoa a criar o próprio acesso.
    ///
    /// Cria o login pendente da pessoa (ou reenvia o convite pendente, invalidando
    /// o link anterior) e manda por e-mail um link de uso único, válido por 7 dias,
    /// onde ela define a senha. Quem convida informa só o e-mail: ninguém digita a
    /// senha de outra pessoa. A pessoa precisa ser membro da organização da sessão.
    ///
    /// - `person_id`: ID Snowflake da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/login-invite`
    #[inline]
    pub fn invite(&self, person_id: &str, body: &InviteBody) -> Call<LoginInviteSentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/login-invite",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// Convida a pessoa como contador da empresa.
    ///
    /// A pessoa precisa ser membro da organização e não ter login. O contador
    /// recebe um link de uso único, válido por 7 dias, e aceita com o login do
    /// escritório dele; não ganha senha aqui. Com convite pendente, reenvia com
    /// link novo. Teto de 3 contadores por empresa.
    ///
    /// - `person_id`: ID Snowflake da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/accountant-invite`
    #[inline]
    pub fn invite_accountant(
        &self,
        person_id: &str,
        body: &AccountantInviteBody,
    ) -> Call<AccountantInvitedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/accountant-invite",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/members` - lista membros de uma organização.
    ///
    /// Retorna `200 OK` com `{ "members": [...] }`. O `organization_id` é
    /// obrigatório como query param. Isolamento de tenant aplicado pela API.
    ///
    /// Rota: `GET /v1/members`
    #[inline]
    pub fn list(&self, organization_id: &str) -> ops::MembersList {
        let mut call = Call::json(&self.0, Method::GET, "/v1/members", &[]);
        call.set_query("organization_id", &organization_id);
        ops::MembersList(call)
    }

    /// Lista os contadores da empresa.
    ///
    /// Todos os estados, mais recentes primeiro: convite pendente, convite vencido,
    /// contador ativo e vínculo encerrado. Contador não ocupa assento.
    ///
    /// Rota: `GET /v1/accountants`
    #[inline]
    pub fn list_accountants(&self) -> ops::MembersListAccountants {
        ops::MembersListAccountants(Call::json(&self.0, Method::GET, "/v1/accountants", &[]))
    }

    /// `GET /v1/members/detailed` - lista membros enriquecidos (pessoa + papel atual).
    ///
    /// A API exige `member.read` na org (403 sem a ação).
    ///
    /// Rota: `GET /v1/members/detailed`
    #[inline]
    pub fn list_detailed(&self, organization_id: &str) -> ops::MembersListDetailed {
        let mut call = Call::json(&self.0, Method::GET, "/v1/members/detailed", &[]);
        call.set_query("organization_id", &organization_id);
        ops::MembersListDetailed(call)
    }

    /// `GET /v1/members/{member_id}/roles` - lista roles atribuídos ao membro.
    ///
    /// Retorna `200 OK` com `{ "roles": [...] }` contendo as atribuições (não os
    /// detalhes do role - use `GET /v1/roles/{role_id}` para isso).
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `GET /v1/members/{member_id}/roles`
    #[inline]
    pub fn list_roles(&self, member_id: &str) -> Call<IamMemberRoleListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/members/{member_id}/roles",
            &[&member_id],
        )
    }

    /// `GET /v1/members/{member_id}/units` - lista unidades associadas ao membro.
    ///
    /// Retorna `200 OK` com `{ "units": [...] }` contendo as associações (não os
    /// detalhes da unidade - use `GET /v1/organization-units/{unit_id}` para isso).
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `GET /v1/members/{member_id}/units`
    #[inline]
    pub fn list_units(&self, member_id: &str) -> Call<IamMemberUnitListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/members/{member_id}/units",
            &[&member_id],
        )
    }

    /// `GET /v1/members/me` - membership do caller na org + ações de permissão.
    ///
    /// Retorna `200 OK` com `{ "member_id", "status", "permissions": [...], "display_name" }`.
    /// `member_id` vazio = caller não é membro ativo da org. Auto-escopado: a UI
    /// usa as ações para esconder controles; a API revalida a cada operação.
    ///
    /// Rota: `GET /v1/members/me`
    #[inline]
    pub fn my_membership(&self, organization_id: &str) -> Call<IamMyMembershipDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/members/me", &[]);
        call.set_query("organization_id", &organization_id);
        call
    }

    /// Manda para a pessoa o link de redefinir a senha.
    ///
    /// O mesmo e-mail do "esqueci minha senha", com o mesmo link de uso único,
    /// vai para o e-mail do login da pessoa. Quem pede escolhe quem, nunca a
    /// senha: ela continua sendo criada só pela própria pessoa, e a atual vale
    /// até lá. A pessoa precisa ser membro da organização da sessão.
    ///
    /// - `person_id`: ID Snowflake da pessoa
    ///
    /// Rota: `POST /v1/persons/{person_id}/password-reset`
    #[inline]
    pub fn password_reset(&self, person_id: &str) -> Call<LoginPasswordResetSentDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/persons/{person_id}/password-reset",
            &[&person_id],
        )
    }

    /// `GET /v1/members/{member_id}/permissions` - resolve permissões efetivas do membro.
    ///
    /// Retorna `200 OK` com `{ "permissions": [...] }`. Cada entrada representa uma
    /// permissão RBAC+ABAC efetiva calculada como a união de todas as `Permission`
    /// dos `Role`s atribuídos ao membro.
    ///
    /// O campo `conditions` é um objeto JSON ABAC (ou `null` se sem condições).
    /// O campo `scope` indica o alcance: `own`, `team` ou `all`.
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `GET /v1/members/{member_id}/permissions`
    #[inline]
    pub fn permissions(&self, member_id: &str) -> Call<IamEffectivePermissionListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/members/{member_id}/permissions",
            &[&member_id],
        )
    }

    /// Grava uma preferência da conta.
    ///
    /// Grava por cima o valor da chave para o usuário da sessão, ou cria a chave.
    /// O valor é JSON qualquer de até 16 KiB e é opaco para a API. A conta tem
    /// no máximo 100 chaves; gravar por cima de uma chave existente sempre passa.
    ///
    /// - `key`: Chave no formato `^[a-z][a-z0-9_.-]{0,63}$`
    ///
    /// Rota: `PUT /v1/me/preferences/{key}`
    #[inline]
    pub fn put_preference(
        &self,
        key: &str,
        body: &UserPreferencePutBody,
    ) -> Call<UserPreferenceDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/me/preferences/{key}", &[&key]);
        call.set_json(body);
        call
    }

    /// `POST /v1/users/resolve` - resolve `user_ids` → `{ user_id, person_id,
    /// display_name }`, escopado ao tenant. Para exibir autores por nome.
    ///
    /// Traduz uma lista de ids de usuário em nomes exibíveis, dentro do escopo do
    /// tenant.
    ///
    /// Existe para telas que mostram autoria: sem ela, cada comentário e cada
    /// lançamento apareceria com um número no lugar do nome, ou obrigaria uma chamada
    /// por pessoa. Ids de fora do tenant simplesmente não voltam, em vez de virar erro.
    ///
    /// Rota: `POST /v1/users/resolve`
    #[inline]
    pub fn resolve_users(&self, body: &MemberResolveUsersBody) -> Call<IamResolvedUserListDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/users/resolve", &[]);
        call.set_json(body);
        call
    }

    /// Encerra o acesso de um contador.
    ///
    /// Vale para convite pendente e para contador ativo. O usuário do contador na
    /// empresa é bloqueado e as sessões dele terminam.
    ///
    /// - `link_id`: ID do vínculo
    ///
    /// Rota: `DELETE /v1/accountants/{link_id}`
    #[inline]
    pub fn revoke_accountant(&self, link_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/accountants/{link_id}",
            &[&link_id],
        )
    }

    /// `DELETE /v1/members/{member_id}/roles/{role_id}` - revoga um role do membro.
    ///
    /// Retorna `204 No Content`. Remove apenas a atribuição específica - outros
    /// roles do membro não são afetados.
    ///
    /// - `member_id`: ID Snowflake do membro
    /// - `role_id`: ID Snowflake do papel a revogar
    ///
    /// Rota: `DELETE /v1/members/{member_id}/roles/{role_id}`
    #[inline]
    pub fn revoke_role(&self, member_id: &str, role_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/members/{member_id}/roles/{role_id}",
            &[&member_id, &role_id],
        )
    }

    /// `DELETE /v1/members/{member_id}/units/{unit_id}` - desassocia da unidade.
    ///
    /// Retorna `204 No Content`. Remove apenas a associação específica ao
    /// `unit_id` - outras unidades do membro não são afetadas.
    ///
    /// - `member_id`: ID Snowflake do membro
    /// - `unit_id`: ID Snowflake da unidade a desassociar
    ///
    /// Rota: `DELETE /v1/members/{member_id}/units/{unit_id}`
    #[inline]
    pub fn revoke_unit(&self, member_id: &str, unit_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/members/{member_id}/units/{unit_id}",
            &[&member_id, &unit_id],
        )
    }

    /// `PUT /v1/members/{member_id}/role` - troca atômica de papel.
    ///
    /// Retorna `204 No Content`. Remove todos os papéis do membro e atribui só o
    /// informado (transação na API). Exige `member.update` na org do membro.
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `PUT /v1/members/{member_id}/role`
    #[inline]
    pub fn set_role(&self, member_id: &str, body: &MemberRoleBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/members/{member_id}/role",
            &[&member_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/members/{member_id}/status` - atualiza o status do membro.
    ///
    /// Retorna `204 No Content`. Permite suspender/reativar um membro sem remover
    /// seus roles ou unidades. A API valida isolamento de tenant.
    ///
    /// - `member_id`: ID Snowflake do membro
    ///
    /// Rota: `PATCH /v1/members/{member_id}/status`
    #[inline]
    pub fn update_status(&self, member_id: &str, body: &MemberStatusBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PATCH,
            "/v1/members/{member_id}/status",
            &[&member_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.organizations`. Acesso: `fz.iam().organizations()`.
#[derive(Debug, Clone)]
pub struct Organizations(pub(crate) Ferrazio);

impl Organizations {
    /// `POST /v1/organizations` - cria uma organização dentro do tenant da sessão.
    ///
    /// Retorna `201 Created` com o `OrganizationSummary` criado.
    ///
    /// Rota: `POST /v1/organizations`
    #[inline]
    pub fn create(&self, body: &CreateOrganizationBody) -> Call<IamOrganizationSummaryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/organizations", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/organizations/{organization_id}` - remove uma organização.
    ///
    /// Retorna `204 No Content`. A API pode rejeitar se houver membros ou
    /// unidades ativas (`409 Conflict`). Isolamento de tenant aplicado pela API.
    ///
    /// - `organization_id`: ID Snowflake da organização
    ///
    /// Rota: `DELETE /v1/organizations/{organization_id}`
    #[inline]
    pub fn delete(&self, organization_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/organizations/{organization_id}",
            &[&organization_id],
        )
    }

    /// `GET /v1/organizations/{organization_id}` - obtém uma organização por ID.
    ///
    /// Sem permissão própria: qualquer membro do tenant lê, porque o
    /// catálogo de ações não tem `organization.read`.
    ///
    /// Retorna `200 OK` ou `404` (também quando o ID pertence a outro tenant).
    ///
    /// - `organization_id`: ID Snowflake da organização
    ///
    /// Rota: `GET /v1/organizations/{organization_id}`
    #[inline]
    pub fn get_one(&self, organization_id: &str) -> Call<IamOrganizationSummaryDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/organizations/{organization_id}",
            &[&organization_id],
        )
    }

    /// `GET /v1/organizations` - lista as organizações onde o caller é membro ativo.
    ///
    /// Retorna `200 OK` com `{ "organizations": [...] }`. A API aplica o escopo
    /// de membership (apenas orgs do `user_id` da sessão) além do isolamento de tenant.
    /// Pedido de chave de API recebe só a organização da chave, aqui, no
    /// `/all` e na sub-árvore.
    ///
    /// Rota: `GET /v1/organizations`
    #[inline]
    pub fn list(&self) -> ops::OrganizationsList {
        ops::OrganizationsList(Call::json(&self.0, Method::GET, "/v1/organizations", &[]))
    }

    /// `GET /v1/organizations/all` - lista TODAS as organizações do tenant.
    ///
    /// Privilegiado: a API exige a permissão RBAC `organization.list_all`. Sem
    /// ela responde `403 Forbidden` (via `status_to_response`). Mesmo envelope
    /// `{ "organizations": [...] }` e mesmos filtros hierárquicos de `list`.
    ///
    /// Rota: `GET /v1/organizations/all`
    #[inline]
    pub fn list_all_organizations(&self) -> ops::OrganizationsListAllOrganizations {
        ops::OrganizationsListAllOrganizations(Call::json(
            &self.0,
            Method::GET,
            "/v1/organizations/all",
            &[],
        ))
    }

    /// `GET /v1/organizations/{organization_id}/subtree` - resolve IDs da sub-árvore.
    ///
    /// Sem permissão própria: qualquer membro do tenant lê, porque o
    /// catálogo de ações não tem `organization.read`.
    ///
    /// Retorna `200 OK` com `{ "ids": ["...", "..."] }` contendo o `organization_id`
    /// raiz mais todos os IDs descendentes recursivos. Útil para consultas de
    /// membership ou permissões que precisam abranger uma sub-árvore inteira.
    ///
    /// - `organization_id`: ID Snowflake da organização raiz da sub-árvore
    ///
    /// Rota: `GET /v1/organizations/{organization_id}/subtree`
    #[inline]
    pub fn subtree(&self, organization_id: &str) -> Call<IamSubtreeDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/organizations/{organization_id}/subtree",
            &[&organization_id],
        )
    }

    /// `PATCH /v1/organizations/{organization_id}` - atualiza uma organização.
    ///
    /// Retorna `204 No Content`. A API valida isolamento de tenant.
    ///
    /// - `organization_id`: ID Snowflake da organização
    ///
    /// Rota: `PATCH /v1/organizations/{organization_id}`
    #[inline]
    pub fn update(&self, organization_id: &str, body: &UpdateOrganizationBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PATCH,
            "/v1/organizations/{organization_id}",
            &[&organization_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.parceiros`. Acesso: `fz.iam().parceiros()`.
#[derive(Debug, Clone)]
pub struct Parceiros(pub(crate) Ferrazio);

impl Parceiros {
    /// `POST /v1/partner/verifications/{id}/check` - confere o codigo.
    ///
    /// Codigo errado tambem responde `200`, com o resultado no corpo. Verificacao
    /// de outro parceiro responde `404`, igual a inexistente.
    ///
    /// - `id`: Verificacao enviada pelo parceiro
    ///
    /// Rota: `POST /v1/partner/verifications/{id}/check` (pública)
    #[inline]
    pub fn check_verification(
        &self,
        id: &str,
        body: &PartnerCheckVerificationDto,
    ) -> Call<PartnerVerificationCheckedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/partner/verifications/{id}/check",
            &[&id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/partner/organizations` - cria organizacao raiz no tenant do
    /// parceiro, com dono e convite de acesso.
    ///
    /// Idempotente por `external_ref`: o mesmo corpo devolve `200` sem novo
    /// e-mail; outro corpo com a mesma referencia, `409`.
    ///
    /// Rota: `POST /v1/partner/organizations` (pública)
    #[inline]
    pub fn create_organization(
        &self,
        body: &PartnerCreateOrganizationDto,
    ) -> Call<PartnerCreatedOrganizationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/partner/organizations", &[]).public();
        call.set_json(body);
        call
    }

    /// `GET /v1/partner/organizations/{id}` - estado da organizacao: login do
    /// dono, instalacao e modulos.
    ///
    /// So enxerga organizacao criada por este parceiro: a de outro parceiro
    /// responde `404`, igual a inexistente.
    ///
    /// - `id`: Organizacao criada pelo parceiro
    ///
    /// Rota: `GET /v1/partner/organizations/{id}` (pública)
    #[inline]
    pub fn get_organization(&self, id: &str) -> Call<PartnerOrganizationDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/partner/organizations/{id}",
            &[&id],
        )
        .public()
    }

    /// `PUT /v1/partner/organizations/{id}/modules` - liga modulos na
    /// organizacao, patrocinados pelo tenant do parceiro. So
    /// acrescenta, nunca desliga; repetir e inofensivo.
    ///
    /// Cada modulo tem de estar no teto da credencial. A resposta traz todos os
    /// modulos ligados na organizacao, nao so os pedidos.
    ///
    /// - `id`: Organizacao criada pelo parceiro
    ///
    /// Rota: `PUT /v1/partner/organizations/{id}/modules` (pública)
    #[inline]
    pub fn grant_modules(
        &self,
        id: &str,
        body: &PartnerGrantModulesDto,
    ) -> Call<PartnerModulesDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/partner/organizations/{id}/modules",
            &[&id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/partner/organizations/{id}/installation` - preinstala o
    /// aplicativo do parceiro sem consentimento. Repetir emite outro par e
    /// revoga a familia de renovacao anterior.
    ///
    /// Os escopos pedidos ficam dentro do teto da credencial do parceiro, e
    /// `billing.modules.write` nunca entra. Organizacao de outro parceiro responde
    /// `404`, igual a inexistente.
    ///
    /// - `id`: Organizacao criada pelo parceiro
    ///
    /// Rota: `POST /v1/partner/organizations/{id}/installation` (pública)
    #[inline]
    pub fn preinstall(&self, id: &str, body: &PartnerPreinstallDto) -> Call<PartnerTokenDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/partner/organizations/{id}/installation",
            &[&id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/partner/verifications` - envia um codigo de 6 digitos (vale
    /// 10 minutos, 5 tentativas, uso unico) com a marca do tenant do parceiro.
    ///
    /// Responde `202` com o id da verificacao, que vai em
    /// `POST /v1/partner/verifications/{id}/check`. O destino tambem tem limite
    /// proprio, alem do limite por cliente.
    ///
    /// Rota: `POST /v1/partner/verifications` (pública)
    #[inline]
    pub fn send_verification(
        &self,
        body: &PartnerSendVerificationDto,
    ) -> Call<PartnerVerificationSentDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/partner/verifications", &[]).public();
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.publishable_keys`. Acesso: `fz.iam().publishable_keys()`.
#[derive(Debug, Clone)]
pub struct PublishableKeys(pub(crate) Ferrazio);

impl PublishableKeys {
    /// `POST /v1/iam/publishable-keys/{key_id}/origins`: cadastra uma origem.
    ///
    /// Só sessão humana com segundo fator fresco (como a API key): origem nova é
    /// quem pode embutir e chamar o checkout com a chave. Esquema e host apenas,
    /// `https` fora de `localhost`; repetir é inofensivo.
    ///
    /// - `key_id`: ID da chave
    ///
    /// Rota: `POST /v1/iam/publishable-keys/{key_id}/origins`
    #[inline]
    pub fn add_origin(
        &self,
        key_id: &str,
        body: &PublishableKeyOriginBody,
    ) -> Call<PublishableKeyDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/iam/publishable-keys/{key_id}/origins",
            &[&key_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/iam/publishable-keys`: emite uma chave publicável na organização
    /// ativa.
    ///
    /// O modo segue o ambiente (`pk_live_` em produção, `pk_test_` em DEV e HML).
    /// As origens entram normalizadas: porta padrão some, maiúsculas viram
    /// minúsculas, e origem com caminho, curinga ou credencial é `422`.
    ///
    /// Rota: `POST /v1/iam/publishable-keys`
    #[inline]
    pub fn create(&self, body: &CreatePublishableKeyBody) -> Call<PublishableKeyDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/iam/publishable-keys", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/iam/publishable-keys`: lista as chaves da organização ativa.
    ///
    /// As revogadas vêm inclusive, com `revoked_at`, cada uma com as suas origens.
    /// Ler não pede segundo fator: o valor da chave é público por natureza.
    ///
    /// Rota: `GET /v1/iam/publishable-keys`
    #[inline]
    pub fn list(&self) -> Call<PublishableKeyListDto> {
        Call::json(&self.0, Method::GET, "/v1/iam/publishable-keys", &[])
    }

    /// `DELETE /v1/iam/publishable-keys/{key_id}/origins?origin=…`: remove uma origem.
    ///
    /// Remover a que não está na lista é inofensivo.
    ///
    /// - `key_id`: ID da chave
    ///
    /// Rota: `DELETE /v1/iam/publishable-keys/{key_id}/origins`
    #[inline]
    pub fn remove_origin(&self, key_id: &str, origin: &str) -> Call<PublishableKeyDto> {
        let mut call = Call::json(
            &self.0,
            Method::DELETE,
            "/v1/iam/publishable-keys/{key_id}/origins",
            &[&key_id],
        );
        call.set_query("origin", &origin);
        call
    }

    /// `DELETE /v1/iam/publishable-keys/{key_id}`: revoga a chave.
    ///
    /// A API guarda a resolução da chave por até 30 segundos; depois disso a
    /// página que ainda a usa recebe `401`.
    ///
    /// - `key_id`: ID da chave a revogar
    ///
    /// Rota: `DELETE /v1/iam/publishable-keys/{key_id}`
    #[inline]
    pub fn revoke(&self, key_id: &str) -> Call<PublishableKeyDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/iam/publishable-keys/{key_id}",
            &[&key_id],
        )
    }
}

/// Rotas de `iam.roles`. Acesso: `fz.iam().roles()`.
#[derive(Debug, Clone)]
pub struct Roles(pub(crate) Ferrazio);

impl Roles {
    /// `GET /v1/permissions` - catálogo global de ações concedíveis.
    ///
    /// Retorna `200 OK` com `{ "permissions": [{ "action", "description" }] }`.
    ///
    /// Rota: `GET /v1/permissions`
    #[inline]
    pub fn catalog(&self, organization_id: &str) -> Call<IamPermissionCatalogDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/permissions", &[]);
        call.set_query("organization_id", &organization_id);
        call
    }

    /// `POST /v1/roles` - cria um role dentro de uma organização.
    ///
    /// Retorna `201 Created` com o `RoleSummary` criado. A API valida que a
    /// `organization_id` pertence ao tenant da sessão.
    ///
    /// Rota: `POST /v1/roles`
    #[inline]
    pub fn create(&self, body: &CreateRoleBody) -> Call<IamRoleSummaryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/roles", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/roles/{role_id}` - remove um role.
    ///
    /// Retorna `204 No Content`. A API pode rejeitar se o role tiver membros
    /// com ele atribuído - nesse caso retorna `409 Conflict`. Isolamento de tenant
    /// aplicado pela API.
    ///
    /// - `role_id`: ID Snowflake do role
    ///
    /// Rota: `DELETE /v1/roles/{role_id}`
    #[inline]
    pub fn delete(&self, role_id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/roles/{role_id}", &[&role_id])
    }

    /// `GET /v1/roles/{role_id}` - obtém um role por ID.
    ///
    /// Retorna `200 OK` ou `404` (incluindo quando pertence a outro tenant).
    ///
    /// - `role_id`: ID Snowflake do role
    ///
    /// Rota: `GET /v1/roles/{role_id}`
    #[inline]
    pub fn get_one(&self, role_id: &str) -> Call<IamRoleSummaryDto> {
        Call::json(&self.0, Method::GET, "/v1/roles/{role_id}", &[&role_id])
    }

    /// `POST /v1/roles/{role_id}/permissions` - concede uma permissão ao role.
    ///
    /// Retorna `201 Created` com o `RolePermissionSummary` criado.
    ///
    /// - `role_id`: ID Snowflake do role
    ///
    /// Rota: `POST /v1/roles/{role_id}/permissions`
    #[inline]
    pub fn grant(&self, role_id: &str, body: &GrantPermissionBody) -> Call<IamRolePermissionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/roles/{role_id}/permissions",
            &[&role_id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/roles` - lista roles de uma organização.
    ///
    /// Retorna `200 OK` com `{ "roles": [...] }`. O `organization_id` é obrigatório.
    /// A API filtra automaticamente pelo tenant da sessão.
    ///
    /// Rota: `GET /v1/roles`
    #[inline]
    pub fn list(&self, organization_id: &str) -> ops::RolesList {
        let mut call = Call::json(&self.0, Method::GET, "/v1/roles", &[]);
        call.set_query("organization_id", &organization_id);
        ops::RolesList(call)
    }

    /// `GET /v1/roles/detailed` - papéis enriquecidos (contagem de membros + permissões).
    ///
    /// Retorna `200 OK` com `{ "roles": [{...role, "member_count", "permissions": [...] }] }`.
    /// Alimenta a tela de Cargos & Permissões numa chamada. A API exige
    /// `role.read` na org (403 sem a ação).
    ///
    /// Rota: `GET /v1/roles/detailed`
    #[inline]
    pub fn list_detailed(&self, organization_id: &str) -> ops::RolesListDetailed {
        let mut call = Call::json(&self.0, Method::GET, "/v1/roles/detailed", &[]);
        call.set_query("organization_id", &organization_id);
        ops::RolesListDetailed(call)
    }

    /// `GET /v1/roles/{role_id}/permissions` - lista permissões do role.
    ///
    /// Retorna `200 OK` com `{ "permissions": [...] }`. Cada entrada inclui
    /// `action`, `scope` e `conditions` (objeto JSON ou `null`).
    ///
    /// - `role_id`: ID Snowflake do role
    ///
    /// Rota: `GET /v1/roles/{role_id}/permissions`
    #[inline]
    pub fn list_permissions(&self, role_id: &str) -> Call<IamRolePermissionListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/roles/{role_id}/permissions",
            &[&role_id],
        )
    }

    /// `DELETE /v1/roles/{role_id}/permissions/{action}` - revoga uma permissão.
    ///
    /// O `action` na URL identifica a permissão dentro do role (não um ID numérico).
    /// Retorna `204 No Content`. A API valida isolamento de tenant.
    ///
    /// - `role_id`: ID Snowflake do role
    /// - `action`: Código da ação a revogar (identificador da permissão no role)
    ///
    /// Rota: `DELETE /v1/roles/{role_id}/permissions/{action}`
    #[inline]
    pub fn revoke(&self, role_id: &str, action: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/roles/{role_id}/permissions/{action}",
            &[&role_id, &action],
        )
    }

    /// `PATCH /v1/roles/{role_id}` - atualiza nome e/ou descrição de um role.
    ///
    /// Retorna `204 No Content`. A API valida isolamento de tenant.
    ///
    /// - `role_id`: ID Snowflake do role
    ///
    /// Rota: `PATCH /v1/roles/{role_id}`
    #[inline]
    pub fn update(&self, role_id: &str, body: &UpdateRoleBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::PATCH, "/v1/roles/{role_id}", &[&role_id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.teams`. Acesso: `fz.iam().teams()`.
#[derive(Debug, Clone)]
pub struct Teams(pub(crate) Ferrazio);

impl Teams {
    /// `POST /v1/teams/{team_id}/members` (`team.update`).
    ///
    /// Idempotente: pôr de novo quem já está devolve 204. A pessoa precisa ser da mesma organização.
    ///
    /// - `team_id`: Id do time
    ///
    /// Rota: `POST /v1/teams/{team_id}/members`
    #[inline]
    pub fn team_add_member(&self, team_id: &str, body: &AddMemberBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/teams/{team_id}/members",
            &[&team_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/teams`: cria um time (`team.create`).
    ///
    /// O time fica dentro de um grupo e herda a área dele quando não declara uma. O cargo base do time soma permissões às de cada pessoa do time.
    ///
    /// Rota: `POST /v1/teams`
    #[inline]
    pub fn team_create(&self, body: &CreateGroupBody) -> Call<IamGroupSummaryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/teams", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/teams/{team_id}` (`team.delete`).
    ///
    /// Apaga o time. As pessoas continuam na organização e no grupo.
    ///
    /// - `team_id`: Id do time
    ///
    /// Rota: `DELETE /v1/teams/{team_id}`
    #[inline]
    pub fn team_delete(&self, team_id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/teams/{team_id}", &[&team_id])
    }

    /// `GET /v1/teams/{team_id}` (`team.read`).
    ///
    /// Devolve o time com o grupo, a área, o cargo base e as contagens. Um grupo com o mesmo id responde 404.
    ///
    /// - `team_id`: Id do time
    ///
    /// Rota: `GET /v1/teams/{team_id}`
    #[inline]
    pub fn team_get(&self, team_id: &str) -> Call<IamGroupSummaryDto> {
        Call::json(&self.0, Method::GET, "/v1/teams/{team_id}", &[&team_id])
    }

    /// `GET /v1/teams` (`team.read`).
    ///
    /// Página por id crescente. Filtra por grupo com `group_id`.
    ///
    /// Rota: `GET /v1/teams`
    #[inline]
    pub fn team_list(&self, organization_id: &str) -> ops::TeamsTeamList {
        let mut call = Call::json(&self.0, Method::GET, "/v1/teams", &[]);
        call.set_query("organization_id", &organization_id);
        ops::TeamsTeamList(call)
    }

    /// `GET /v1/teams/{team_id}/members` (`team.read`).
    ///
    /// Página de pessoas do time, com o nome de cada uma.
    ///
    /// - `team_id`: Id do time
    ///
    /// Rota: `GET /v1/teams/{team_id}/members`
    #[inline]
    pub fn team_members(&self, team_id: &str) -> ops::TeamsTeamMembers {
        ops::TeamsTeamMembers(Call::json(
            &self.0,
            Method::GET,
            "/v1/teams/{team_id}/members",
            &[&team_id],
        ))
    }

    /// `DELETE /v1/teams/{team_id}/members/{member_id}` (`team.update`).
    ///
    /// Idempotente: tirar quem não está devolve 204.
    ///
    /// - `team_id`: Id do time
    /// - `member_id`: Vínculo da pessoa
    ///
    /// Rota: `DELETE /v1/teams/{team_id}/members/{member_id}`
    #[inline]
    pub fn team_remove_member(&self, team_id: &str, member_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/teams/{team_id}/members/{member_id}",
            &[&team_id, &member_id],
        )
    }

    /// `PATCH /v1/teams/{team_id}` (`team.update`).
    ///
    /// Troca nome, descrição, grupo, área ou cargo base. Mandar `role_id` vazio tira o cargo base.
    ///
    /// - `team_id`: Id do time
    ///
    /// Rota: `PATCH /v1/teams/{team_id}`
    #[inline]
    pub fn team_update(&self, team_id: &str, body: &UpdateGroupBody) -> Call<IamGroupSummaryDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/teams/{team_id}", &[&team_id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `iam.units`. Acesso: `fz.iam().units()`.
#[derive(Debug, Clone)]
pub struct Units(pub(crate) Ferrazio);

impl Units {
    /// `POST /v1/organization-units` - cria uma unidade dentro de uma organização.
    ///
    /// Retorna `201 Created` com o `OrganizationUnitSummary` criado.
    ///
    /// Rota: `POST /v1/organization-units`
    #[inline]
    pub fn create(&self, body: &CreateOrganizationUnitBody) -> Call<IamOrganizationUnitSummaryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/organization-units", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/organization-units/{unit_id}` - remove uma unidade.
    ///
    /// Retorna `204 No Content`. A API pode rejeitar se houver membros
    /// associados à unidade (`409 Conflict`). Isolamento de tenant aplicado.
    ///
    /// - `unit_id`: ID Snowflake da unidade
    ///
    /// Rota: `DELETE /v1/organization-units/{unit_id}`
    #[inline]
    pub fn delete(&self, unit_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/organization-units/{unit_id}",
            &[&unit_id],
        )
    }

    /// `GET /v1/organization-units/{unit_id}` - obtém uma unidade por ID.
    ///
    /// Sem permissão própria: qualquer membro do tenant lê, porque o
    /// catálogo de ações não tem `organization.read`.
    ///
    /// Retorna `200 OK` ou `404` (incluindo quando o ID pertence a outro tenant).
    ///
    /// - `unit_id`: ID Snowflake da unidade
    ///
    /// Rota: `GET /v1/organization-units/{unit_id}`
    #[inline]
    pub fn get_one(&self, unit_id: &str) -> Call<IamOrganizationUnitSummaryDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/organization-units/{unit_id}",
            &[&unit_id],
        )
    }

    /// `GET /v1/organization-units` - lista unidades de uma organização.
    ///
    /// Sem permissão própria: qualquer membro do tenant lê, porque o
    /// catálogo de ações não tem `organization.read`.
    ///
    /// Retorna `200 OK` com `{ "units": [...] }`. O `organization_id` é obrigatório
    /// como query param. A API valida isolamento de tenant.
    ///
    /// Rota: `GET /v1/organization-units`
    #[inline]
    pub fn list(&self, organization_id: &str) -> ops::UnitsList {
        let mut call = Call::json(&self.0, Method::GET, "/v1/organization-units", &[]);
        call.set_query("organization_id", &organization_id);
        ops::UnitsList(call)
    }

    /// `GET /v1/organization-units/{unit_id}/subtree` - resolve IDs da sub-árvore.
    ///
    /// Sem permissão própria: qualquer membro do tenant lê, porque o
    /// catálogo de ações não tem `organization.read`.
    ///
    /// Retorna `200 OK` com `{ "ids": ["...", "..."] }` contendo o `unit_id` raiz
    /// mais todos os IDs de unidades descendentes recursivos. Útil para consultas
    /// de membership ou permissões escopadas por sub-árvore de unidades.
    ///
    /// - `unit_id`: ID Snowflake da unidade raiz da sub-árvore
    ///
    /// Rota: `GET /v1/organization-units/{unit_id}/subtree`
    #[inline]
    pub fn subtree(&self, unit_id: &str) -> Call<IamSubtreeDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/organization-units/{unit_id}/subtree",
            &[&unit_id],
        )
    }

    /// `PATCH /v1/organization-units/{unit_id}` - atualiza nome/descrição da unidade.
    ///
    /// Retorna `204 No Content`. A API valida isolamento de tenant.
    ///
    /// - `unit_id`: ID Snowflake da unidade
    ///
    /// Rota: `PATCH /v1/organization-units/{unit_id}`
    #[inline]
    pub fn update(&self, unit_id: &str, body: &UpdateOrganizationUnitBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PATCH,
            "/v1/organization-units/{unit_id}",
            &[&unit_id],
        );
        call.set_json(body);
        call
    }
}
