//! Chamadas com parâmetros opcionais do módulo `iam`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AccountantLinkPageDto, AuthorizePreviewDto, EmailSuggestionListDto, IamDomainListDto,
    IamFiscalPeriodPolicyDto, IamGroupMemberPageDto, IamGroupPageDto, IamMemberDetailListDto,
    IamMemberListDto, IamOrganizationListDto, IamOrganizationUnitListDto, IamRoleDetailListDto,
    IamRoleListDto, IamTeamPageDto, LocationCityListDto, LocationPostalAddressDto,
    LocationStateListDto, PersonDuplicateGroupPageDto, PersonPageDto, PersonSettingsDto,
    PersonSummaryDto, UserPreferencesDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `iam().apps().authorize_preview`.
    AppsAuthorizePreview -> AuthorizePreviewDto
}
impl AppsAuthorizePreview {
    /// Escopos separados por espaço. Ausente pede só os obrigatórios.
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Valor opaco do aplicativo, devolvido como veio.
    #[inline]
    pub fn state(mut self, state: &str) -> Self {
        self.0.set_query("state", &state);
        self
    }
}

operation! {
    /// Chamada de `iam().cadastro().create`.
    CadastroCreate -> PersonSummaryDto
}
impl CadastroCreate {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve a pessoa criada (201 de novo, sem gravar outra e sem o 409 de documento); a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `iam().cadastro().get_settings`.
    CadastroGetSettings -> PersonSettingsDto
}
impl CadastroGetSettings {
    /// Escopo opcional por organização (vazio = escopo tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `iam().cadastro().list_duplicates`.
    CadastroListDuplicates -> PersonDuplicateGroupPageDto
}
impl CadastroListDuplicates {
    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Grupos por página (0 = padrão da API)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }
}
paginated!(CadastroListDuplicates, PersonDuplicateGroupPageDto, items);

operation! {
    /// Chamada de `iam().cadastro().list_persons`.
    CadastroListPersons -> PersonPageDto
}
impl CadastroListPersons {
    /// Filtro por tipo: individual | legal (vazio = todos)
    #[inline]
    pub fn person_type(mut self, person_type: &str) -> Self {
        self.0.set_query("person_type", &person_type);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Tamanho da página (0 = padrão da API)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Busca: nome, razão social ou fantasia contendo o texto (sem acento e sem caixa), documento contendo as letras e dígitos digitados (texto com dígito, só letras, dígitos e pontuação de documento, 3 ou mais) ou e-mail exato (texto com `@`). Vazio lista todos; 2 a 100 caracteres
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Só quem tem esta etiqueta, sem caixa. Vazio lista todas
    #[inline]
    pub fn tag(mut self, tag: &str) -> Self {
        self.0.set_query("tag", &tag);
        self
    }
}
paginated!(CadastroListPersons, PersonPageDto, items);

operation! {
    /// Chamada de `iam().cadastro().search`.
    CadastroSearch -> EmailSuggestionListDto
}
impl CadastroSearch {
    /// Sugestões por resposta (0 = 100, teto 200)
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}

operation! {
    /// Chamada de `iam().domains().list`.
    DomainsList -> IamDomainListDto
}
impl DomainsList {
    /// Inclui os revogados (padrão: false)
    #[inline]
    pub fn include_revoked(mut self, include_revoked: bool) -> Self {
        self.0.set_query("include_revoked", &include_revoked);
        self
    }
}

operation! {
    /// Chamada de `iam().fiscal().get_policy`.
    FiscalGetPolicy -> IamFiscalPeriodPolicyDto
}
impl FiscalGetPolicy {
    /// Escopo opcional por organização (vazio = escopo tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `iam().groups().group_list`.
    GroupsGroupList -> IamGroupPageDto
}
impl GroupsGroupList {
    /// Tamanho da página (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(GroupsGroupList, IamGroupPageDto, items);

operation! {
    /// Chamada de `iam().groups().group_members`.
    GroupsGroupMembers -> IamGroupMemberPageDto
}
impl GroupsGroupMembers {
    /// Tamanho da página (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(GroupsGroupMembers, IamGroupMemberPageDto, items);

operation! {
    /// Chamada de `iam().locations().list_cities`.
    LocationsListCities -> LocationCityListDto
}
impl LocationsListCities {
    /// País em ISO-2; ausente assume BR
    #[inline]
    pub fn country(mut self, country: &str) -> Self {
        self.0.set_query("country", &country);
        self
    }
}

operation! {
    /// Chamada de `iam().locations().list_states`.
    LocationsListStates -> LocationStateListDto
}
impl LocationsListStates {
    /// País em ISO-2; ausente assume BR
    #[inline]
    pub fn country(mut self, country: &str) -> Self {
        self.0.set_query("country", &country);
        self
    }
}

operation! {
    /// Chamada de `iam().locations().lookup_postal_code`.
    LocationsLookupPostalCode -> LocationPostalAddressDto
}
impl LocationsLookupPostalCode {
    /// País em ISO-2; ausente assume BR
    #[inline]
    pub fn country(mut self, country: &str) -> Self {
        self.0.set_query("country", &country);
        self
    }
}

operation! {
    /// Chamada de `iam().members().get_preferences`.
    MembersGetPreferences -> UserPreferencesDto
}
impl MembersGetPreferences {
    /// Chaves separadas por vírgula (`hub,outra`), de 1 a 20.
    #[inline]
    pub fn keys(mut self, keys: &str) -> Self {
        self.0.set_query("keys", &keys);
        self
    }
}

operation! {
    /// Chamada de `iam().members().list`.
    MembersList -> IamMemberListDto
}
impl MembersList {
    /// Tamanho da página (padrão 50, teto 500)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (`next_page_token`)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(MembersList, IamMemberListDto, items);

operation! {
    /// Chamada de `iam().members().list_accountants`.
    MembersListAccountants -> AccountantLinkPageDto
}
impl MembersListAccountants {
    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(MembersListAccountants, AccountantLinkPageDto, items);

operation! {
    /// Chamada de `iam().members().list_detailed`.
    MembersListDetailed -> IamMemberDetailListDto
}
impl MembersListDetailed {
    /// Tamanho da página (padrão 50, teto 500)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (`next_page_token`)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(MembersListDetailed, IamMemberDetailListDto, items);

operation! {
    /// Chamada de `iam().organizations().list`.
    OrganizationsList -> IamOrganizationListDto
}
impl OrganizationsList {
    /// 0 = todas | 1 = raízes | 2 = filhas de parent_organization_id
    #[inline]
    pub fn parent_filter(mut self, parent_filter: i32) -> Self {
        self.0.set_query("parent_filter", &parent_filter);
        self
    }

    /// Pai (Snowflake) quando parent_filter=2
    #[inline]
    pub fn parent_organization_id(mut self, parent_organization_id: &str) -> Self {
        self.0
            .set_query("parent_organization_id", &parent_organization_id);
        self
    }

    /// Máximo de resultados (0 = padrão da API)
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}

operation! {
    /// Chamada de `iam().organizations().list_all_organizations`.
    OrganizationsListAllOrganizations -> IamOrganizationListDto
}
impl OrganizationsListAllOrganizations {
    /// 0 = todas | 1 = raízes | 2 = filhas de parent_organization_id
    #[inline]
    pub fn parent_filter(mut self, parent_filter: i32) -> Self {
        self.0.set_query("parent_filter", &parent_filter);
        self
    }

    /// Pai (Snowflake) quando parent_filter=2
    #[inline]
    pub fn parent_organization_id(mut self, parent_organization_id: &str) -> Self {
        self.0
            .set_query("parent_organization_id", &parent_organization_id);
        self
    }

    /// Máximo de resultados (0 = padrão da API)
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}

operation! {
    /// Chamada de `iam().roles().list`.
    RolesList -> IamRoleListDto
}
impl RolesList {
    /// Tamanho da página (padrão 50, teto 500)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (`next_page_token`)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(RolesList, IamRoleListDto, items);

operation! {
    /// Chamada de `iam().roles().list_detailed`.
    RolesListDetailed -> IamRoleDetailListDto
}
impl RolesListDetailed {
    /// Tamanho da página (padrão 50, teto 500)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (`next_page_token`)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(RolesListDetailed, IamRoleDetailListDto, items);

operation! {
    /// Chamada de `iam().teams().team_list`.
    TeamsTeamList -> IamTeamPageDto
}
impl TeamsTeamList {
    /// Tamanho da página (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TeamsTeamList, IamTeamPageDto, items);

operation! {
    /// Chamada de `iam().teams().team_members`.
    TeamsTeamMembers -> IamGroupMemberPageDto
}
impl TeamsTeamMembers {
    /// Tamanho da página (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TeamsTeamMembers, IamGroupMemberPageDto, items);

operation! {
    /// Chamada de `iam().units().list`.
    UnitsList -> IamOrganizationUnitListDto
}
impl UnitsList {
    /// Máximo de resultados (0 = padrão da API)
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}
