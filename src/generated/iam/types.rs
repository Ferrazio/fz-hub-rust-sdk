//! Tipos do módulo `iam`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Body de `POST /v1/persons/{person_id}/accountant-invite`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantInviteBody {
    /// E-mail do contador, para onde vai o link.
    pub email: String,
}

impl AccountantInviteBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
        }
    }
}

/// Convite de contador mandado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantInvitedDto {
    /// E-mail para onde foi o link.
    pub email: String,
    /// Validade do link, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_seconds: i64,
    /// ID do vínculo criado (ou do convite pendente reenviado).
    pub id: String,
}

/// Contador da empresa: convite pendente, convite vencido, ativo ou encerrado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantLinkDto {
    /// Aceite, instante RFC 3339 UTC; `null` enquanto não aceito.
    pub accepted_at: Option<DateTime<Utc>>,
    /// Criação do convite, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// E-mail para onde foi o convite.
    pub email: String,
    /// Vencimento do convite, instante RFC 3339 UTC; `null` quando não há.
    pub expires_at: Option<DateTime<Utc>>,
    /// Nome do tenant de casa (o escritório) do contador; vazio antes do aceite.
    pub home_tenant_name: String,
    /// ID do vínculo.
    pub id: String,
    /// Nome da pessoa convidada.
    pub person_name: String,
    /// Encerramento, instante RFC 3339 UTC; `null` enquanto vale.
    pub revoked_at: Option<DateTime<Utc>>,
    /// Estado do vínculo.
    ///
    /// Valores: `pending`, `expired`, `active`, `revoked`.
    pub status: IamAccountantLinkStatus,
    /// Usuário do contador na empresa.
    pub user_id: String,
}

/// Página de contadores da empresa, mais recentes primeiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountantLinkPageDto {
    /// Os contadores desta página.
    pub items: Vec<AccountantLinkDto>,
    /// Cursor opaco da próxima página; `null` na última.
    pub next_page_token: Option<String>,
}

impl crate::Page for AccountantLinkPageDto {
    fn next_page_token(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }
}

impl crate::ItemPage for AccountantLinkPageDto {
    type Item = AccountantLinkDto;
    fn into_items(self) -> Vec<AccountantLinkDto> {
        self.items
    }
}

/// Body de `POST.../members`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddMemberBody {
    /// Vínculo (members.id) da pessoa na organização.
    pub member_id: String,
}

impl AddMemberBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>) -> Self {
        Self {
            member_id: member_id.into(),
        }
    }
}

/// Body de `POST /v1/persons/{person_id}/addresses`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddressAddBody {
    /// Classificação semântica do endereço.
    ///
    /// Valores aceitos: `"residential"`, `"commercial"`, `"billing"`,
    /// `"delivery"`, `"other"`. Qualquer outro valor retorna `422`.
    pub address_type: IamAddressType,
    /// Cidade (ex.: `"São Paulo"`).
    pub city: String,
    /// Complemento do endereço, ex.: `"Apto 42"`, `"Bloco B"` (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complement: Nullable<String>,
    /// Código de país ISO 3166-1 alpha-2 (ex.: `"BR"`, `"US"`).
    pub country: String,
    /// Indica se este deve ser o endereço principal para o tipo informado.
    ///
    /// Se `true`, a API pode rebaixar outro endereço do mesmo tipo que
    /// já estava marcado como principal.
    pub is_main: bool,
    /// Bairro (ex.: `"Bela Vista"`).
    pub neighborhood: String,
    /// Número do imóvel (ex.: `"1000"`, `"S/N"`).
    pub number: String,
    /// CEP no formato bruto, sem formatação (ex.: `"01310100"`).
    /// Máximo 20 caracteres para acomodar formatos internacionais.
    pub postal_code: String,
    /// Sigla do estado/província (ex.: `"SP"`, `"RJ"`).
    pub state: String,
    /// Nome da rua, avenida, travessa, etc. (ex.: `"Av. Paulista"`).
    pub street: String,
}

impl AddressAddBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: AddressAddBodyRequired) -> Self {
        Self {
            address_type: required.address_type,
            city: required.city,
            country: required.country,
            is_main: required.is_main,
            neighborhood: required.neighborhood,
            number: required.number,
            postal_code: required.postal_code,
            state: required.state,
            street: required.street,
            complement: Nullable::Absent,
        }
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<Nullable<String>>) -> Self {
        self.complement = complement.into();
        self
    }
}

/// Campos obrigatórios de [`AddressAddBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct AddressAddBodyRequired {
    /// Classificação semântica do endereço.
    ///
    /// Valores aceitos: `"residential"`, `"commercial"`, `"billing"`,
    /// `"delivery"`, `"other"`. Qualquer outro valor retorna `422`.
    pub address_type: IamAddressType,
    /// Cidade (ex.: `"São Paulo"`).
    pub city: String,
    /// Código de país ISO 3166-1 alpha-2 (ex.: `"BR"`, `"US"`).
    pub country: String,
    /// Indica se este deve ser o endereço principal para o tipo informado.
    ///
    /// Se `true`, a API pode rebaixar outro endereço do mesmo tipo que
    /// já estava marcado como principal.
    pub is_main: bool,
    /// Bairro (ex.: `"Bela Vista"`).
    pub neighborhood: String,
    /// Número do imóvel (ex.: `"1000"`, `"S/N"`).
    pub number: String,
    /// CEP no formato bruto, sem formatação (ex.: `"01310100"`).
    /// Máximo 20 caracteres para acomodar formatos internacionais.
    pub postal_code: String,
    /// Sigla do estado/província (ex.: `"SP"`, `"RJ"`).
    pub state: String,
    /// Nome da rua, avenida, travessa, etc. (ex.: `"Av. Paulista"`).
    pub street: String,
}

/// Body de `PATCH /v1/addresses/{address_id}`.
///
/// Substituição completa dos campos do endereço (semântica de PUT: todos os
/// campos obrigatórios devem ser fornecidos). O `address_id` na URL
/// identifica o registro; não é aceito no corpo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddressUpdateBody {
    /// Novo tipo de endereço. Valores aceitos: `"residential"`, `"commercial"`,
    /// `"billing"`, `"delivery"`, `"other"`. `422` se inválido.
    pub address_type: IamAddressType,
    /// Cidade.
    pub city: String,
    /// Complemento do endereço (opcional). Ausente ou `null` **apaga** o
    /// complemento gravado: o corpo é o endereço inteiro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complement: Nullable<String>,
    /// Código de país ISO 3166-1 alpha-2 (ex.: `"BR"`).
    pub country: String,
    /// Define se este é o endereço principal. Se `true`, a API pode
    /// rebaixar o anterior endereço principal do mesmo tipo.
    pub is_main: bool,
    /// Bairro.
    pub neighborhood: String,
    /// Número do imóvel (ex.: `"1000"`, `"S/N"`).
    pub number: String,
    /// CEP no formato bruto sem formatação (ex.: `"01310100"`).
    pub postal_code: String,
    /// Sigla do estado/província (ex.: `"SP"`).
    pub state: String,
    /// Nome da rua, avenida, travessa, etc.
    pub street: String,
}

impl AddressUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: AddressUpdateBodyRequired) -> Self {
        Self {
            address_type: required.address_type,
            city: required.city,
            country: required.country,
            is_main: required.is_main,
            neighborhood: required.neighborhood,
            number: required.number,
            postal_code: required.postal_code,
            state: required.state,
            street: required.street,
            complement: Nullable::Absent,
        }
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<Nullable<String>>) -> Self {
        self.complement = complement.into();
        self
    }
}

/// Campos obrigatórios de [`AddressUpdateBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct AddressUpdateBodyRequired {
    /// Novo tipo de endereço. Valores aceitos: `"residential"`, `"commercial"`,
    /// `"billing"`, `"delivery"`, `"other"`. `422` se inválido.
    pub address_type: IamAddressType,
    /// Cidade.
    pub city: String,
    /// Código de país ISO 3166-1 alpha-2 (ex.: `"BR"`).
    pub country: String,
    /// Define se este é o endereço principal. Se `true`, a API pode
    /// rebaixar o anterior endereço principal do mesmo tipo.
    pub is_main: bool,
    /// Bairro.
    pub neighborhood: String,
    /// Número do imóvel (ex.: `"1000"`, `"S/N"`).
    pub number: String,
    /// CEP no formato bruto sem formatação (ex.: `"01310100"`).
    pub postal_code: String,
    /// Sigla do estado/província (ex.: `"SP"`).
    pub state: String,
    /// Nome da rua, avenida, travessa, etc.
    pub street: String,
}

/// A resposta da emissão: a chave **mais o segredo bruto**.
///
/// 🚨 O `secret` aparece aqui e em lugar nenhum mais, nem na listagem, nem numa
/// releitura. É plano de propósito (sem envelope `{key: …}`): quem integra lê
/// `.secret` direto da resposta do `201`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyCreatedDto {
    /// RFC3339.
    pub created_at: DateTime<Utc>,
    /// RFC3339.
    pub expires_at: DateTime<Utc>,
    /// Snowflake da chave, em decimal.
    pub id: String,
    /// Os primeiros caracteres da chave, para reconhecê-la numa lista. Nunca o
    /// valor inteiro.
    pub key_prefix: String,
    /// RFC3339, ou `null` enquanto a chave nunca foi usada.
    pub last_used_at: Option<DateTime<Utc>>,
    /// `live` ou `test`.
    pub mode: ApiKeyModeDto,
    /// Rótulo humano dado na criação.
    pub name: String,
    /// Organização da chave, Snowflake em decimal: a ativa de quem a emitiu.
    /// `null` em chave emitida numa sessão sem organização.
    pub organization_id: Option<String>,
    /// Até onde a chave vai a partir de `organization_id`. `organization`: só
    /// ela, e pedido com `X-Organization-Id` de outra é recusado. `subtree`:
    /// ela e as descendentes, escolhidas por pedido com `X-Organization-Id`.
    pub organization_scope: ApiKeyOrganizationScopeDto,
    /// Escopo: as ações que a chave pode exercer na organização dela.
    pub permissions: Vec<String>,
    /// RFC3339, ou `null` enquanto a chave está ativa.
    pub revoked_at: Option<DateTime<Utc>>,
    /// O valor `fz_…` completo. Única exposição.
    pub secret: Secret,
}

/// Os três handlers
/// deste módulo declaravam o corpo como valor livre, e o `openapi.json` saía com
/// `"schema": {}`: gerador de cliente nenhum produz esses tipos, e eles são os
/// dois primeiros passos de qualquer integração.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyDto {
    /// RFC3339.
    pub created_at: DateTime<Utc>,
    /// RFC3339.
    pub expires_at: DateTime<Utc>,
    /// Snowflake da chave, em decimal.
    pub id: String,
    /// Os primeiros caracteres da chave, para reconhecê-la numa lista. Nunca o
    /// valor inteiro.
    pub key_prefix: String,
    /// RFC3339, ou `null` enquanto a chave nunca foi usada.
    pub last_used_at: Option<DateTime<Utc>>,
    /// `live` ou `test`.
    pub mode: ApiKeyModeDto,
    /// Rótulo humano dado na criação.
    pub name: String,
    /// Organização da chave, Snowflake em decimal: a ativa de quem a emitiu.
    /// `null` em chave emitida numa sessão sem organização.
    pub organization_id: Option<String>,
    /// Até onde a chave vai a partir de `organization_id`. `organization`: só
    /// ela, e pedido com `X-Organization-Id` de outra é recusado. `subtree`:
    /// ela e as descendentes, escolhidas por pedido com `X-Organization-Id`.
    pub organization_scope: ApiKeyOrganizationScopeDto,
    /// Escopo: as ações que a chave pode exercer na organização dela.
    pub permissions: Vec<String>,
    /// RFC3339, ou `null` enquanto a chave está ativa.
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Envelope da listagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyListDto {
    /// As chaves do próprio usuário, sem segredo.
    pub keys: Vec<ApiKeyDto>,
    /// Quantas chaves ativas o usuário pode ter ao mesmo tempo: 10 pela regra
    /// da casa, ou o que o suporte concedeu a ele.
    pub max_active: i32,
    /// Quantas chaves o usuário pode criar por hora, contando as revogadas: 3
    /// pela regra da casa, ou o que o suporte concedeu a ele.
    pub max_creations_per_hour: i32,
}

string_enum! {
    /// Modo de uma chave de API.
    pub enum ApiKeyModeDto {
        Live = "live",
        Test = "test",
    }
}

string_enum! {
    /// Alcance de uma chave de API na árvore de organizações (emenda de
    /// 05/10/2026).
    pub enum ApiKeyOrganizationScopeDto {
        Organization = "organization",
        Subtree = "subtree",
    }
}

/// O token de sessão que a troca da chave de API devolve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiKeySessionDto {
    /// RFC3339: quando o token morre.
    pub expires_at: DateTime<Utc>,
    /// Segundos até expirar, conveniência de quem agenda a renovação.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Snowflake do vínculo, ou `null` quando a chave não tem um.
    pub member_id: Option<String>,
    /// Snowflake da organização, ou `null` quando a chave não tem uma.
    pub organization_id: Option<String>,
    /// Alcance da chave. Com `subtree`, o token aceita `X-Organization-Id` de
    /// uma organização abaixo de `organization_id` em que o dono tenha vínculo
    /// ativo; sem o cabeçalho, o pedido roda em `organization_id`.
    pub organization_scope: ApiKeyOrganizationScopeDto,
    /// O escopo da chave, congelado no token. O token nasce na organização
    /// acima, como a chave.
    pub permissions: Vec<String>,
    /// RFC3339: a partir de quando cabe pedir outro. Antes disso a troca
    /// responde `429` e o token vigente continua valendo.
    pub reissue_allowed_at: DateTime<Utc>,
    /// Snowflake do tenant, em decimal.
    pub tenant_id: String,
    /// O token opaco. Vai em `Authorization: Bearer` nas chamadas seguintes.
    pub token: Secret,
    /// Sempre `"Bearer"`.
    pub token_type: BearerTokenType,
    /// Snowflake do usuário dono da chave.
    pub user_id: String,
}

/// Aplicativo criado, com o primeiro segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppClientCreatedDto {
    /// O aplicativo como ficou cadastrado.
    pub client: AppClientDto,
    /// O primeiro segredo, mostrado só agora.
    pub secret: AppClientIssuedSecretDto,
}

/// Resultado do desligamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppClientDisabledDto {
    /// `false` quando já estava desligado.
    pub changed: bool,
    /// O aplicativo depois do desligamento.
    pub client: AppClientDto,
    /// Sessões `fzat_` derrubadas agora.
    #[serde(with = "crate::wire::exact")]
    pub sessions_dropped: i64,
}

/// Aplicativo da organização como o painel vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppClientDto {
    /// `false` depois de desligado; religar é só pela operação.
    pub active: bool,
    /// Instalações ativas (só na própria organização, por ser privado).
    #[serde(with = "crate::wire::exact")]
    pub active_installations: i64,
    /// `fzc_` + 20 caracteres, sorteado na criação.
    pub client_id: String,
    /// Quando foi cadastrado (RFC 3339).
    pub created_at: String,
    /// Descrição curta; `null` se não tem.
    pub description: Option<String>,
    /// Endereço `https` que recebe os eventos; `null` se não tem.
    pub events_url: Option<String>,
    /// Endereço `https` do logo; `null` se não tem.
    pub logo_url: Option<String>,
    /// Nome que a tela de consentimento mostra.
    pub name: String,
    /// Escopos que a pessoa pode desmarcar no consentimento.
    pub optional_scopes: Vec<String>,
    /// Endereços de volta da autorização (1 a 10).
    pub redirect_uris: Vec<String>,
    /// Escopos que o aplicativo sempre pede.
    pub required_scopes: Vec<String>,
    /// Segredos emitidos, só os metadados.
    pub secrets: Vec<AppClientSecretDto>,
    /// Última alteração do cadastro (RFC 3339).
    pub updated_at: String,
    /// Sempre `private` no cadastro pela organização.
    pub visibility: String,
    /// Site do aplicativo; `null` se não tem.
    pub website_url: Option<String>,
}

/// Segredo recém-emitido: **mostrado uma vez**, guarde já.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppClientIssuedSecretDto {
    /// Aplicativo dono do segredo.
    pub client_id: String,
    /// `fzcs_...`. Não há como ler de novo.
    pub secret: Secret,
    /// Id do segredo (Snowflake, em string).
    pub secret_id: String,
}

/// Lista dos aplicativos da organização (no máximo 10 ativos, sem cursor).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppClientListDto {
    /// Aplicativos da organização, ativos e desligados.
    pub items: Vec<AppClientDto>,
}

/// Metadados de um segredo do aplicativo; o segredo em si nunca volta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppClientSecretDto {
    /// Quando foi emitido (RFC 3339).
    pub created_at: String,
    /// Quem emitiu (`user:<id>`, ou o operador).
    pub created_by: String,
    /// Vencimento: o antigo passa a vencer 24 h depois do primeiro uso do novo.
    pub expires_at: Option<String>,
    /// `null` enquanto o segredo nunca foi usado numa troca de token.
    pub first_used_at: Option<String>,
    /// Id do segredo (Snowflake, em string).
    pub id: String,
    /// Ainda autentica.
    pub live: bool,
    /// Quando foi revogado (RFC 3339); `null` se não foi.
    pub revoked_at: Option<String>,
}

/// Um aparelho do app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppDeviceDto {
    /// Marca do app.
    pub brand: String,
    /// Registro, RFC 3339.
    pub created_at: String,
    /// Id do aparelho.
    pub device_id: String,
    /// Última emissão de grant, RFC 3339; `null` quando nunca emitiu.
    pub last_grant_at: Option<String>,
    /// `android` ou `ios`.
    pub platform: String,
    /// Chave pública X25519, base64url.
    pub public_key: String,
}

/// Lista de aparelhos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppDeviceListDto {
    /// Do mais novo ao mais antigo, no máximo 20.
    pub items: Vec<AppDeviceDto>,
}

/// Uma instalação de aplicativo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppInstallationDto {
    /// Nome do aplicativo.
    pub app_name: String,
    /// `fzc_<slug>` do aplicativo.
    pub client_id: String,
    /// Instalação (Snowflake, em string).
    pub installation_id: String,
    /// RFC 3339.
    pub installed_at: String,
    /// Usuário que aprovou por último.
    pub installed_by: String,
    /// Nome de exibição de quem aprovou por último; `null` quando a pessoa
    /// não existe mais e sempre em `GET /v1/oauth/installation`, em que o
    /// próprio aplicativo lê a instalação e não recebe nome de pessoa.
    pub installed_by_name: Option<String>,
    /// Organização da instalação (Snowflake, em string).
    pub organization_id: String,
    /// Ausente enquanto ativa.
    pub revoked_at: Option<String>,
    /// Escopos concedidos.
    pub scopes: Vec<String>,
    /// `active` ou `revoked`.
    pub status: AppInstallationStatus,
    /// Tenant da instalação (Snowflake, em string).
    pub tenant_id: String,
    /// RFC 3339.
    pub updated_at: String,
}

/// Instalações da organização do contexto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppInstallationListDto {
    /// Instalações da organização.
    pub items: Vec<AppInstallationDto>,
}

string_enum! {
    /// Situação da instalação do aplicativo: só documenta os valores, o fio é texto.
    pub enum AppInstallationStatus {
        Active = "active",
        Revoked = "revoked",
    }
}

/// Um escopo pedido, com o texto do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppScopeDto {
    /// Ação do escopo (`modulo.recurso.acao`).
    pub action: String,
    /// Texto que a tela de consentimento mostra para o escopo.
    pub description: String,
    /// Declarado obrigatório pelo aplicativo: não pode ser desmarcado.
    pub required: bool,
}

/// Resultado da desinstalação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppUninstallDto {
    /// `false` quando já estava desinstalada.
    pub revoked: bool,
}

/// Corpo da aprovação: o pedido original, a organização e os escopos marcados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizeApproveBody {
    /// `fzc_<slug>`.
    pub client_id: String,
    /// PKCE (RFC 7636): base64url do SHA-256 do verificador.
    pub code_challenge: String,
    /// Sempre `S256`.
    pub code_challenge_method: String,
    /// Organização em que o aplicativo será instalado (Snowflake, em string).
    pub organization_id: String,
    /// Igual, byte a byte, a um dos cadastrados no cliente.
    pub redirect_uri: String,
    /// Sempre `code`.
    pub response_type: String,
    /// Escopos separados por espaço, como vieram na autorização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<String>,
    /// Escopos opcionais que quem aprova marcou. Os obrigatórios entram sempre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    /// Valor opaco do aplicativo, devolvido como veio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub state: Nullable<String>,
}

impl AuthorizeApproveBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: AuthorizeApproveBodyRequired) -> Self {
        Self {
            client_id: required.client_id,
            code_challenge: required.code_challenge,
            code_challenge_method: required.code_challenge_method,
            organization_id: required.organization_id,
            redirect_uri: required.redirect_uri,
            response_type: required.response_type,
            scope: Nullable::Absent,
            scopes: None,
            state: Nullable::Absent,
        }
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<String>>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Preenche `scopes`.
    #[must_use]
    #[inline]
    pub fn scopes(mut self, scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.scopes = Some(scopes.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `state`.
    #[must_use]
    #[inline]
    pub fn state(mut self, state: impl Into<Nullable<String>>) -> Self {
        self.state = state.into();
        self
    }
}

/// Campos obrigatórios de [`AuthorizeApproveBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct AuthorizeApproveBodyRequired {
    /// `fzc_<slug>`.
    pub client_id: String,
    /// PKCE (RFC 7636): base64url do SHA-256 do verificador.
    pub code_challenge: String,
    /// Sempre `S256`.
    pub code_challenge_method: String,
    /// Organização em que o aplicativo será instalado (Snowflake, em string).
    pub organization_id: String,
    /// Igual, byte a byte, a um dos cadastrados no cliente.
    pub redirect_uri: String,
    /// Sempre `code`.
    pub response_type: String,
}

/// Corpo da recusa: o pedido original, para o `iam` conferir o retorno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizeDenyBody {
    /// `fzc_<slug>`.
    pub client_id: String,
    /// PKCE (RFC 7636): base64url do SHA-256 do verificador.
    pub code_challenge: String,
    /// Sempre `S256`.
    pub code_challenge_method: String,
    /// Igual, byte a byte, a um dos cadastrados no cliente.
    pub redirect_uri: String,
    /// Sempre `code`.
    pub response_type: String,
    /// Escopos separados por espaço, como vieram na autorização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<String>,
    /// Valor opaco do aplicativo, devolvido como veio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub state: Nullable<String>,
}

impl AuthorizeDenyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        client_id: impl Into<String>,
        code_challenge: impl Into<String>,
        code_challenge_method: impl Into<String>,
        redirect_uri: impl Into<String>,
        response_type: impl Into<String>,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            code_challenge: code_challenge.into(),
            code_challenge_method: code_challenge_method.into(),
            redirect_uri: redirect_uri.into(),
            response_type: response_type.into(),
            scope: Nullable::Absent,
            state: Nullable::Absent,
        }
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<String>>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Preenche `state`.
    #[must_use]
    #[inline]
    pub fn state(mut self, state: impl Into<Nullable<String>>) -> Self {
        self.state = state.into();
        self
    }
}

/// O que a página de consentimento mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizePreviewDto {
    /// Nome do aplicativo.
    pub app_name: String,
    /// `fzc_<slug>` do aplicativo.
    pub client_id: String,
    /// Organizações em que quem aprova pode instalar o aplicativo.
    pub organizations: Vec<EligibleOrganizationDto>,
    /// Escopos pedidos, com descrição e obrigatoriedade.
    pub scopes: Vec<AppScopeDto>,
}

/// Endereço de volta ao aplicativo, que a página segue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizeRedirectDto {
    /// Presente só na aprovação.
    pub installation_id: Option<String>,
    /// URL de retorno do aplicativo, já com `code` ou `error` e o `state`.
    pub redirect_to: String,
}

string_enum! {
    /// Tipo do token devolvido: só documenta o valor único.
    pub enum BearerTokenType {
        Bearer = "Bearer",
    }
}

/// Body de `PUT /v1/persons/{id}/billing-contact`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BillingContactBody {
    /// E-mail de cobrança. Vazio ou omitido limpa (volta ao padrão).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_email: Option<String>,
    /// WhatsApp de cobrança com DDD; sem `+`, um número de 10 ou 11 dígitos
    /// ganha o país 55. Vazio ou omitido limpa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_whatsapp: Option<String>,
}

impl BillingContactBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            billing_email: None,
            billing_whatsapp: None,
        }
    }

    /// Preenche `billing_email`.
    #[must_use]
    #[inline]
    pub fn billing_email(mut self, billing_email: impl Into<String>) -> Self {
        self.billing_email = Some(billing_email.into());
        self
    }

    /// Preenche `billing_whatsapp`.
    #[must_use]
    #[inline]
    pub fn billing_whatsapp(mut self, billing_whatsapp: impl Into<String>) -> Self {
        self.billing_whatsapp = Some(billing_whatsapp.into());
        self
    }
}

string_enum! {
    /// De onde veio o contato resolvido.
    pub enum BillingContactSource {
        Billing = "billing",
        Main = "main",
        First = "first",
    }
}

/// Resposta de `POST /v1/iam/cache-grants`: um dos dois campos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CacheGrantDto {
    /// O token `fzcg1.<payload>.<assinatura>`, quando emitido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant: Option<String>,
    /// `device_removed`, `member_removed` ou `policy_off`, quando recusado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

/// A política do cache da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CachePolicyDto {
    /// Ligada. Desligada por padrão.
    pub enabled: bool,
    /// Carência offline, de 0 a 30 dias.
    pub offline_grace_days: i32,
    /// Retenção por coleção, em dias, nunca acima do registro do app.
    pub retention_days: BTreeMap<String, i32>,
    /// Última gravação, RFC 3339; `null` quando nunca gravada.
    pub updated_at: Option<String>,
}

/// O operador de caixa, sem o hash do PIN.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CashOperatorDto {
    /// Código de operador; `null` = sem código.
    pub code: Option<String>,
    /// Já tem PIN.
    pub has_pin: bool,
    /// Cinco PINs errados travam até o gestor destravar.
    pub locked: bool,
    /// Membro da organização do contexto; `null` em `/v1/me` sem organização.
    pub member_id: Option<String>,
    /// Pessoa (Snowflake).
    pub person_id: String,
    /// Quando o PIN foi definido.
    pub pin_set_at: Option<DateTime<Utc>>,
}

/// Dados públicos de uma empresa pelo CNPJ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompanyLookup {
    /// `true` quando a situação é `ATIVA`.
    pub active: bool,
    /// Município.
    pub city: String,
    /// Só dígitos (ou letras e dígitos, no CNPJ alfanumérico).
    pub cnpj: String,
    /// Complemento do endereço, vazio quando não há.
    pub complement: String,
    /// E-mail de contato publicado, vazio quando não há.
    pub email: String,
    /// Código IBGE do município, vazio quando não se acha.
    pub ibge_code: String,
    /// Razão social.
    pub legal_name: String,
    /// Natureza jurídica como a Receita publica.
    pub legal_nature: String,
    /// Código da natureza jurídica (`2135` é empresário individual).
    pub legal_nature_code: String,
    /// `true` quando a empresa é MEI.
    pub mei: bool,
    /// Bairro.
    pub neighborhood: String,
    /// Número do endereço (`S/N` quando a Receita publica assim).
    pub number: String,
    /// `YYYY-MM-DD` ou vazio.
    pub opening_date: String,
    /// Quadro de sócios e administradores (QSA), vazio quando o provedor não informa.
    pub partners: Vec<CompanyLookupPartner>,
    /// Só dígitos, DDD incluído.
    pub phones: Vec<String>,
    /// CEP só com dígitos.
    pub postal_code: String,
    /// CNAE da atividade principal, só dígitos.
    pub primary_cnae: String,
    /// Descrição da atividade principal.
    pub primary_cnae_description: String,
    /// Situação cadastral (`ATIVA`, `BAIXADA`, `INAPTA`...).
    pub registration_status: String,
    /// Capital social em centavos; ausente quando o provedor não informa.
    #[serde(default, with = "crate::wire::exact")]
    pub share_capital_cents: Option<i64>,
    /// `true` quando a empresa é optante do Simples Nacional.
    pub simples: bool,
    /// Porte como a Receita publica.
    pub size: String,
    /// UF, duas letras.
    pub state: String,
    /// Logradouro.
    pub street: String,
    /// Nome fantasia, vazio quando a empresa não tem.
    pub trade_name: String,
}

/// Sócio ou administrador do quadro societário (QSA).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompanyLookupPartner {
    /// Faixa etária publicada pela Receita (`31 a 40 anos`...), vazia quando não informada.
    pub age_range: String,
    /// Como a Receita publica: CPF mascarado (`***123456**`) ou CNPJ inteiro.
    pub document: String,
    /// `YYYY-MM-DD` ou vazio.
    pub entry_date: String,
    /// Pessoa física, empresa, estrangeiro ou desconhecido.
    pub kind: CompanyPartnerKind,
    /// Nome do sócio ou administrador como a Receita publica.
    pub name: String,
    /// Qualificação (`Sócio-Administrador`, `Sócio`...).
    pub qualification: String,
}

string_enum! {
    /// Quem é o sócio, pelo identificador da Receita (só documenta os valores).
    pub enum CompanyPartnerKind {
        Person = "person",
        Company = "company",
        Foreign = "foreign",
        Unknown = "unknown",
    }
}

/// Corpo de criação de uma API key.
///
/// A chave nasce na organização ativa de quem emite. Por padrão vale só nela;
/// com `organization_scope = "subtree"` vale também nas organizações abaixo
/// dela (emenda de 05/10/2026). Campo desconhecido é `422`: um
/// cliente que ainda mande `organizations` recebe a recusa, e não uma chave
/// com escopo que ele não pediu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateApiKeyBody {
    /// Data de expiração escolhida (`YYYY-MM-DD`). Se preenchida, prevalece sobre
    /// `ttl_days` (expira às 12:00 UTC desse dia). Vazia → usa `ttl_days`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_on: Option<NaiveDate>,
    /// `live` (padrão, prefixo `fz_`) ou `test` (prefixo `test_`). Com `permissions` vazio, a chave de teste recebe o
    /// preset `["pay.checkout.create"]` em vez de herdar tudo do criador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ApiKeyModeDto>,
    /// Rótulo humano da chave (ex.: "Integração ERP externo").
    pub name: String,
    /// Até onde a chave vai a partir da organização ativa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization_scope: Option<ApiKeyOrganizationScopeDto>,
    /// Escopo: ações que a chave poderá exercer. Vazio → herda TODAS as
    /// permissões do criador na organização ativa; não-vazio → validado ⊆ das
    /// dele ali pelo `iam`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<String>>,
    /// TTL em dias (opcional; 0/ausente → default do serviço).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_days: Option<i32>,
}

impl CreateApiKeyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            expires_on: None,
            mode: None,
            organization_scope: None,
            permissions: None,
            ttl_days: None,
        }
    }

    /// Preenche `expires_on`.
    #[must_use]
    #[inline]
    pub fn expires_on(mut self, expires_on: NaiveDate) -> Self {
        self.expires_on = Some(expires_on);
        self
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: ApiKeyModeDto) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Preenche `organization_scope`.
    #[must_use]
    #[inline]
    pub fn organization_scope(mut self, organization_scope: ApiKeyOrganizationScopeDto) -> Self {
        self.organization_scope = Some(organization_scope);
        self
    }

    /// Preenche `permissions`.
    #[must_use]
    #[inline]
    pub fn permissions(mut self, permissions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.permissions = Some(permissions.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `ttl_days`.
    #[must_use]
    #[inline]
    pub fn ttl_days(mut self, ttl_days: i32) -> Self {
        self.ttl_days = Some(ttl_days);
        self
    }
}

/// Corpo do cadastro. O `client_id` é sorteado pelo `iam`; dono e
/// visibilidade vêm da sessão, nunca do corpo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateAppClientBody {
    /// Descrição curta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Endereço `https` que recebe os eventos (desinstalação etc.).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub events_url: Nullable<String>,
    /// Endereço `https` do logo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub logo_url: Nullable<String>,
    /// Nome que a tela de consentimento mostra.
    pub name: String,
    /// Escopos que a pessoa pode desmarcar no consentimento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional_scopes: Option<Vec<String>>,
    /// Endereços de volta da autorização, comparados byte a byte (1 a 10).
    pub redirect_uris: Vec<String>,
    /// Escopos que o aplicativo sempre pede. Só os que quem cadastra tem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_scopes: Option<Vec<String>>,
    /// Site do aplicativo (`https`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub website_url: Nullable<String>,
}

impl CreateAppClientBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        name: impl Into<String>,
        redirect_uris: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            name: name.into(),
            redirect_uris: redirect_uris.into_iter().map(Into::into).collect(),
            description: Nullable::Absent,
            events_url: Nullable::Absent,
            logo_url: Nullable::Absent,
            optional_scopes: None,
            required_scopes: None,
            website_url: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `events_url`.
    #[must_use]
    #[inline]
    pub fn events_url(mut self, events_url: impl Into<Nullable<String>>) -> Self {
        self.events_url = events_url.into();
        self
    }

    /// Preenche `logo_url`.
    #[must_use]
    #[inline]
    pub fn logo_url(mut self, logo_url: impl Into<Nullable<String>>) -> Self {
        self.logo_url = logo_url.into();
        self
    }

    /// Preenche `optional_scopes`.
    #[must_use]
    #[inline]
    pub fn optional_scopes(
        mut self,
        optional_scopes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.optional_scopes = Some(optional_scopes.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `required_scopes`.
    #[must_use]
    #[inline]
    pub fn required_scopes(
        mut self,
        required_scopes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.required_scopes = Some(required_scopes.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `website_url`.
    #[must_use]
    #[inline]
    pub fn website_url(mut self, website_url: impl Into<Nullable<String>>) -> Self {
        self.website_url = website_url.into();
        self
    }
}

/// Body de criação de grupo ou time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateGroupBody {
    /// Cargo cujas permissões todo membro recebe (vazio = nenhum).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_role_id: Option<String>,
    /// Descrição, até 500 caracteres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Só time: o grupo a que pertence (vazio = time solto). Em grupo, recusado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    /// Nome, 1 a 80 caracteres, único na organização por tipo.
    pub name: String,
    /// Organização dona (Snowflake decimal).
    pub organization_id: String,
    /// Unidade da área (vazio = sem unidade).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<String>,
}

impl CreateGroupBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, organization_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            organization_id: organization_id.into(),
            base_role_id: None,
            description: None,
            group_id: None,
            unit_id: None,
        }
    }

    /// Preenche `base_role_id`.
    #[must_use]
    #[inline]
    pub fn base_role_id(mut self, base_role_id: impl Into<String>) -> Self {
        self.base_role_id = Some(base_role_id.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `group_id`.
    #[must_use]
    #[inline]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<String>) -> Self {
        self.unit_id = Some(unit_id.into());
        self
    }
}

/// Body de `POST /v1/iam/themes`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateIamThemeBody {
    /// Ativa o tema criado na mesma escrita.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activate: Option<bool>,
    /// A `version` do documento que quem grava leu. Diferente da atual: `409`.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
    /// O tema a criar.
    pub theme: IamThemeContentBody,
}

impl CreateIamThemeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64, theme: IamThemeContentBody) -> Self {
        Self {
            expected_version,
            theme,
            activate: None,
        }
    }

    /// Preenche `activate`.
    #[must_use]
    #[inline]
    pub fn activate(mut self, activate: bool) -> Self {
        self.activate = Some(activate);
        self
    }
}

/// Body de `POST /v1/organizations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateOrganizationBody {
    /// Email de contato principal da organização. Opcional. Máximo 255 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_mail: Option<String>,
    /// Nome de exibição da organização (ex.: `"Filial São Paulo"`). Obrigatório.
    pub display_name: String,
    /// CNPJ ou CPF sem formatação (apenas dígitos), ou código externo de
    /// identificação fiscal. Opcional. Máximo 20 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// Tipo da organização, conjunto fechado: `headquarters`, `branch`,
    /// `franchise` ou `other`. Vazio = default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org_kind: Option<IamOrgKind>,
    /// ID da organização pai (Snowflake decimal string). Vazio = organização raiz.
    ///
    /// Deve pertencer ao mesmo tenant. A API rejeita referências cross-tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_organization_id: Option<String>,
    /// Status operacional: `inactive`, `active`, `blocked` ou `deleted`. Vazio = padrão da API.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<IamOrgStatus>,
}

impl CreateOrganizationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            contact_mail: None,
            document: None,
            org_kind: None,
            parent_organization_id: None,
            status: None,
        }
    }

    /// Preenche `contact_mail`.
    #[must_use]
    #[inline]
    pub fn contact_mail(mut self, contact_mail: impl Into<String>) -> Self {
        self.contact_mail = Some(contact_mail.into());
        self
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<String>) -> Self {
        self.document = Some(document.into());
        self
    }

    /// Preenche `org_kind`.
    #[must_use]
    #[inline]
    pub fn org_kind(mut self, org_kind: IamOrgKind) -> Self {
        self.org_kind = Some(org_kind);
        self
    }

    /// Preenche `parent_organization_id`.
    #[must_use]
    #[inline]
    pub fn parent_organization_id(mut self, parent_organization_id: impl Into<String>) -> Self {
        self.parent_organization_id = Some(parent_organization_id.into());
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: IamOrgStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// Body de `POST /v1/organization-units`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateOrganizationUnitBody {
    /// Descrição livre da finalidade ou escopo da unidade. Opcional.
    /// Máximo 2000 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome da unidade (ex.: `"Financeiro"`, `"TI"`, `"Filial RJ"`). Obrigatório.
    pub name: String,
    /// ID Snowflake (decimal string) da organização à qual esta unidade pertence.
    /// Deve pertencer ao tenant da sessão. Obrigatório. Máximo 64 chars.
    pub organization_id: String,
    /// ID Snowflake da unidade pai (para criar sub-unidades). Vazio = unidade raiz
    /// dentro da organização. Máximo 64 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_unit_id: Option<String>,
}

impl CreateOrganizationUnitBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, organization_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            organization_id: organization_id.into(),
            description: None,
            parent_unit_id: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `parent_unit_id`.
    #[must_use]
    #[inline]
    pub fn parent_unit_id(mut self, parent_unit_id: impl Into<String>) -> Self {
        self.parent_unit_id = Some(parent_unit_id.into());
        self
    }
}

/// Corpo de criação de uma chave publicável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePublishableKeyBody {
    /// Rótulo humano da chave (ex.: "Loja virtual").
    pub name: String,
    /// Origens que podem usar a chave (`https://loja.exemplo.com.br`). Sem
    /// caminho, sem curinga; `http` só para `localhost` numa chave de teste.
    /// Até 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origins: Option<Vec<String>>,
    /// Teto de requisições por minuto da chave, somado em todas as páginas que
    /// a usam. Ausente ou `0`: 600. Aceito de 10 a 6000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requests_per_minute: Option<i32>,
}

impl CreatePublishableKeyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            origins: None,
            requests_per_minute: None,
        }
    }

    /// Preenche `origins`.
    #[must_use]
    #[inline]
    pub fn origins(mut self, origins: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.origins = Some(origins.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `requests_per_minute`.
    #[must_use]
    #[inline]
    pub fn requests_per_minute(mut self, requests_per_minute: i32) -> Self {
        self.requests_per_minute = Some(requests_per_minute);
        self
    }
}

/// Body de `POST /v1/roles`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateRoleBody {
    /// Descrição da finalidade do role (ex.: `"Acesso completo ao módulo financeiro"`).
    /// Opcional. Máximo 2000 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome do role (ex.: `"admin"`, `"financial_manager"`, `"viewer"`).
    /// Deve ser único dentro da organização. Máximo 100 chars.
    pub name: String,
    /// ID Snowflake da organização à qual o role pertence. Deve estar no mesmo
    /// tenant. O role poderá ser atribuído apenas a membros desta organização.
    pub organization_id: String,
}

impl CreateRoleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, organization_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            organization_id: organization_id.into(),
            description: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Body de `POST /v1/iam/themes/{id}/duplicate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DuplicateIamThemeBody {
    /// A palavra do sufixo no idioma de quem copia (`copy`, `cópia`). Ausente:
    /// `cópia`. Até 20 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub copy_label: Nullable<String>,
    /// A `version` do documento que quem grava leu. Diferente da atual: `409`.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
}

impl DuplicateIamThemeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64) -> Self {
        Self {
            expected_version,
            copy_label: Nullable::Absent,
        }
    }

    /// Preenche `copy_label`.
    #[must_use]
    #[inline]
    pub fn copy_label(mut self, copy_label: impl Into<Nullable<String>>) -> Self {
        self.copy_label = copy_label.into();
        self
    }
}

/// Uma organização em que quem aprova tem vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EligibleOrganizationDto {
    /// Quem aprova tem `iam.apps.install` nela.
    pub can_install: bool,
    /// Escopos já concedidos na instalação existente; vazio sem instalação.
    pub granted_scopes: Vec<String>,
    /// Presente quando o aplicativo já está instalado nela.
    pub installation_id: Option<String>,
    /// Escopos pedidos que quem aprova não tem nela.
    pub missing_scopes: Vec<String>,
    /// Nome da organização.
    pub name: String,
    /// Organização (Snowflake, em string).
    pub organization_id: String,
}

/// Body de `POST /v1/persons/{person_id}/emails`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailAddBody {
    /// Endereço de email completo e válido (ex.: `"contato@empresa.com.br"`).
    pub email_address: String,
    /// Indica se este deve ser o email principal da pessoa. Se `true`, a API pode rebaixar outro email que estava marcado como principal.
    pub is_main: bool,
}

impl EmailAddBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email_address: impl Into<String>, is_main: bool) -> Self {
        Self {
            email_address: email_address.into(),
            is_main,
        }
    }
}

/// Um endereço do cadastro e de quem é.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailSuggestionDto {
    /// Nome da pessoa no cadastro.
    pub display_name: String,
    /// O endereço, em minúsculas.
    pub email: String,
    /// Snowflake da pessoa (decimal string).
    pub person_id: String,
    /// `individual` ou `legal`.
    pub person_type: IamPersonType,
}

/// Os endereços que começam pelo prefixo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailSuggestionListDto {
    /// Em ordem de endereço.
    pub items: Vec<EmailSuggestionDto>,
    /// Havia mais que o limite: pedir de novo com um prefixo maior.
    pub truncated: bool,
}

/// Body de `PATCH /v1/emails/{email_id}`.
///
/// Permite alterar apenas o flag `is_main` de um email existente. O endereço
/// em si (`email_address`) é imutável após a criação para preservar trilhas de
/// auditoria - trocar o endereço requer remover e adicionar um novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailUpdateBody {
    /// Define se este email passa a ser o principal da pessoa. Se `true`, a API pode rebaixar o email que estava marcado como principal.
    pub is_main: bool,
}

impl EmailUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_main: bool) -> Self {
        Self { is_main }
    }
}

/// Body de `POST /v1/roles/{role_id}/permissions`.
///
/// Concede uma permissão RBAC+ABAC ao role. A combinação `(role_id, action)`
/// deve ser única - a API rejeita duplicatas (ou substitui, dependendo da
/// implementação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GrantPermissionBody {
    /// Código da ação que esta permissão autoriza.
    ///
    /// Um código do catálogo `GET /v1/permissions` (ex.: `"member.read"`,
    /// `"pay.contas-receber.titulo.read"`). Máximo 100 chars.
    /// Este valor é usado como identificador na revogação (`DELETE.../permissions/{action}`).
    pub action: String,
    /// Condições ABAC opcionais como objeto JSON livre.
    ///
    /// Exemplos: `{"amount_limit": 10000}`, `{"allowed_hours": "08-18"}`.
    /// Ausente ou `null` = sem condições (permissão incondicional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conditions: Option<Value>,
    /// Nível de escopo no qual a permissão se aplica.
    ///
    /// Um de três valores: `"own"` (só o que é do próprio membro), `"team"`
    /// (a subárvore de unidades dele) ou `"all"` (toda a organização ativa). Outro valor
    /// é 422.
    pub scope: IamPermissionScope,
}

impl GrantPermissionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(action: impl Into<String>, scope: IamPermissionScope) -> Self {
        Self {
            action: action.into(),
            scope,
            conditions: None,
        }
    }

    /// Preenche `conditions`.
    #[must_use]
    #[inline]
    pub fn conditions(mut self, conditions: Value) -> Self {
        self.conditions = Some(conditions);
        self
    }
}

/// Uma ação efetiva: o escopo mais amplo entre as origens, e todas elas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamAccessGrantDto {
    /// Ação (permissão), no formato `recurso.acao`.
    pub action: String,
    /// Escopo mais amplo entre as origens: `own`, `team` ou `all`.
    pub scope: IamPermissionScope,
    /// Todas as origens que concedem a ação.
    pub sources: Vec<IamAccessSourceDto>,
}

/// De onde veio uma permissão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamAccessSourceDto {
    /// ID do cargo, grupo ou time.
    pub id: String,
    /// Tipo da origem.
    ///
    /// Valores: `role`, `group`, `team`.
    pub kind: IamAccessSourceKind,
    /// Nome do cargo, grupo ou time.
    pub name: String,
}

string_enum! {
    /// Origem de uma permissão efetiva: só documenta os valores, o
    /// fio é texto.
    pub enum IamAccessSourceKind {
        Role = "role",
        Group = "group",
        Team = "team",
    }
}

string_enum! {
    /// Estado do vínculo do contador: só documenta os valores, o
    /// fio é texto.
    pub enum IamAccountantLinkStatus {
        Pending = "pending",
        Expired = "expired",
        Active = "active",
        Revoked = "revoked",
    }
}

/// O que a tela de quem está logado precisa para se pintar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamActiveThemeDto {
    /// Templates que o tenant pode usar.
    pub allowed_templates: Vec<String>,
    /// Camada da organização ativa. `null`: a organização não tem camada.
    pub organization: Option<IamOrganizationAppearanceDto>,
    /// Tenant da sessão (Snowflake, em string).
    pub tenant_id: String,
    /// Tema ativo. `null`: vale o tema do site.
    pub theme: Option<IamThemeDto>,
    /// Versão do documento de temas.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

string_enum! {
    /// Tipo de endereço: só documenta os valores, o fio é texto.
    pub enum IamAddressType {
        Residential = "residential",
        Commercial = "commercial",
        Billing = "billing",
        Delivery = "delivery",
        Other = "other",
    }
}

string_enum! {
    /// Tipo de endereço, como sai na leitura: só documenta os valores, o
    /// fio é texto.
    pub enum IamAddressTypeOrUnspecified {
        Residential = "residential",
        Commercial = "commercial",
        Billing = "billing",
        Delivery = "delivery",
        Other = "other",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Tipo da conta bancária: só documenta os valores, o fio é texto.
    pub enum IamBankAccountType {
        Checking = "checking",
        Savings = "savings",
    }
}

string_enum! {
    /// Tipo societário: só documenta os valores, o fio é texto.
    pub enum IamCompanyType {
        Mei = "mei",
        Me = "me",
        Epp = "epp",
        Eireli = "eireli",
        Ltda = "ltda",
        Sa = "sa",
        Other = "other",
    }
}

string_enum! {
    /// Tipo societário, como sai na leitura: só documenta os valores, o
    /// fio é texto. `unspecified` é o valor de quem ainda não preencheu.
    pub enum IamCompanyTypeOrUnspecified {
        Mei = "mei",
        Me = "me",
        Epp = "epp",
        Eireli = "eireli",
        Ltda = "ltda",
        Sa = "sa",
        Other = "other",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Situação do certificado do domínio próprio: só documenta os
    /// valores, o fio é texto.
    pub enum IamDomainCertStatus {
        None = "none",
        Pending = "pending",
        Active = "active",
        Failed = "failed",
    }
}

string_enum! {
    /// Resultado da consulta DNS do domínio próprio: só documenta
    /// os valores, o fio é texto.
    pub enum IamDomainCheckOutcome {
        Verified = "verified",
        AlreadyVerified = "already_verified",
        RecordNotFound = "record_not_found",
        LookupFailed = "lookup_failed",
        TooSoon = "too_soon",
        VerifiedElsewhere = "verified_elsewhere",
    }
}

/// Domínio próprio de login do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamDomainDto {
    /// Última conversa com a API sobre o certificado (RFC 3339).
    pub cert_checked_at: Option<DateTime<Utc>>,
    /// `null` quando ativo ou ainda sem
    /// pedido.
    pub cert_error: Option<String>,
    /// Certificado do domínio: `none`, `pending`, `active` ou `failed`.
    pub cert_status: IamDomainCertStatus,
    /// Nome do registro TXT que prova a posse, ex.: `_ferrazio-challenge.hub.acme.com.br`.
    pub challenge_record: String,
    /// Valor a publicar no TXT, ex.: `fz-verify=<token>`.
    pub challenge_value: String,
    /// Alvo do CNAME que o cliente cria no DNS dele.
    pub cname_target: String,
    /// Cadastro (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Hostname normalizado, ex.: `hub.acme.com.br`.
    pub domain: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `true` quando é o domínio primário do tenant (links de e-mail e
    /// redirecionamentos usam ele).
    pub is_primary: bool,
    /// `true` quando a posse foi provada e o domínio não foi revogado.
    pub is_verified: bool,
    /// Resultado da última consulta que não provou: `record_not_found`,
    /// `lookup_failed` ou `verified_elsewhere`.
    pub last_check_error: Option<String>,
    /// Última consulta ao DNS (RFC 3339).
    pub last_checked_at: Option<DateTime<Utc>>,
    /// Última revisão periódica do TXT (RFC 3339).
    pub last_recheck_at: Option<DateTime<Utc>>,
    /// Uso do domínio: `login`.
    pub purpose: IamDomainPurpose,
    /// Revisões seguidas sem o TXT. Três revogam o domínio.
    pub recheck_failures: i32,
    /// Revogação (RFC 3339). `null` = vivo.
    pub revoked_at: Option<DateTime<Utc>>,
    /// Quem revogou: `tenant`, `operator` ou `txt_missing` (revisão
    /// periódica sem o TXT). `null` = vivo.
    pub revoked_reason: Option<IamDomainRevokeReason>,
    /// `true` quando o domínio já atende login: provado, vivo e com
    /// certificado ativo.
    pub serves_login: bool,
    /// Quando a posse foi provada (RFC 3339). `null` = pendente.
    pub verified_at: Option<DateTime<Utc>>,
}

/// Lista de domínios do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamDomainListDto {
    /// Domínios, do mais novo para o mais antigo.
    pub items: Vec<IamDomainDto>,
    /// `true` quando o tenant só deixa entrar pelo domínio próprio:
    /// no hub a conta dele aparece só como link para o domínio.
    pub login_domain_only: bool,
}

string_enum! {
    /// Uso do domínio próprio: só documenta os valores, o fio é texto.
    pub enum IamDomainPurpose {
        Login = "login",
    }
}

string_enum! {
    /// Quem revogou o domínio próprio: só documenta os valores, o
    /// fio é texto.
    pub enum IamDomainRevokeReason {
        Tenant = "tenant",
        Operator = "operator",
        TxtMissing = "txt_missing",
    }
}

/// Resultado de `POST /v1/iam/domains/{id}/verify`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamDomainVerifyDto {
    /// Domínio depois da consulta.
    pub domain: IamDomainDto,
    /// Valores TXT achados no nome do desafio, para o painel mostrar o que
    /// está publicado quando não bate.
    pub found: Vec<String>,
    /// `verified`, `already_verified`, `record_not_found`, `lookup_failed`,
    /// `too_soon` (menos de 15 s desde a última consulta) ou
    /// `verified_elsewhere` (outro tenant provou antes).
    pub outcome: IamDomainCheckOutcome,
}

string_enum! {
    /// Critério que juntou um grupo de suspeita de duplicata: só
    /// documenta os valores, o fio é texto.
    pub enum IamDuplicateMatchKind {
        Document = "document",
        Email = "email",
        Unspecified = "unspecified",
    }
}

/// Permissão RBAC+ABAC efetiva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamEffectivePermissionDto {
    /// Ação (ex.: `member.read`).
    pub action: String,
    /// Condição ABAC, como objeto JSON; `null` quando não há refinamento.
    pub conditions: Option<Map<String, Value>>,
    /// Alcance: `own`, `team` ou `all`.
    pub scope: IamPermissionScope,
}

/// Permissões efetivas de um membro: a união das permissões dos cargos dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamEffectivePermissionListDto {
    /// As permissões.
    pub permissions: Vec<IamEffectivePermissionDto>,
}

/// Política de manutenção de período fiscal fechado, por tenant ou por organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamFiscalPeriodPolicyDto {
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Prazo máximo de manutenção depois do fechamento, em dias; `0` = sem janela.
    pub max_maintenance_days: i32,
    /// Organização da política; vazio = escopo tenant (vale para as organizações sem política própria).
    pub organization_id: String,
    /// Tenant dono da política.
    pub tenant_id: String,
    /// Última alteração, instante RFC 3339 UTC; `null` na política padrão, que
    /// nunca foi gravada.
    pub updated_at: Option<DateTime<Utc>>,
    /// Membro da última alteração (pode ser vazio).
    pub updated_by_member_id: String,
}

string_enum! {
    /// Tipo do registro: grupo ou time: só documenta os valores, o fio é texto.
    pub enum IamGroupKind {
        Group = "group",
        Team = "team",
    }
}

/// Pessoa num grupo ou time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamGroupMemberDto {
    /// Entrada no grupo ou time, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Vínculo (membro) da pessoa.
    pub member_id: String,
}

/// Página de pessoas de um grupo ou time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamGroupMemberPageDto {
    /// As pessoas desta página.
    pub members: Vec<IamGroupMemberDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for IamGroupMemberPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IamGroupMemberPageDto {
    type Item = IamGroupMemberDto;
    fn into_items(self) -> Vec<IamGroupMemberDto> {
        self.members
    }
}

/// Página de grupos da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamGroupPageDto {
    /// Os grupos desta página.
    pub groups: Vec<IamGroupSummaryDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for IamGroupPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IamGroupPageDto {
    type Item = IamGroupSummaryDto;
    fn into_items(self) -> Vec<IamGroupSummaryDto> {
        self.groups
    }
}

/// Grupo ou time vivo. Datas em RFC 3339 UTC; texto vazio = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamGroupSummaryDto {
    /// Cargo cujas permissões todo membro recebe (vazio = nenhum).
    pub base_role_id: String,
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Descrição (pode ser vazia).
    pub description: String,
    /// Só time: o grupo a que pertence (vazio = time solto).
    pub group_id: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Tipo. Valores: `group`, `team`.
    pub kind: IamGroupKind,
    /// Membros vivos.
    #[serde(with = "crate::wire::exact")]
    pub member_count: i64,
    /// Nome de exibição.
    pub name: String,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// Unidade da área (vazio = sem unidade).
    pub unit_id: String,
    /// Última alteração, instante RFC 3339 UTC; `null` quando nunca foi alterado.
    pub updated_at: Option<DateTime<Utc>>,
}

/// IdP OIDC do tenant. Nunca carrega o segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamIdpDto {
    /// Client id registrado no IdP.
    pub client_id: String,
    /// Referência do segredo dentro do cofre.
    pub client_secret_ref: String,
    /// Cadastro (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Nome no botão da tela de entrada.
    pub display_name: String,
    /// Claim do e-mail.
    pub email_claim: String,
    /// Domínios de e-mail atendidos.
    pub email_domains: Vec<String>,
    /// `true` quando aparece na entrada.
    pub enabled: bool,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Emissor OIDC.
    pub issuer: String,
    /// Claim do nome.
    pub name_claim: String,
    /// Valor de `provider` para `POST /v1/auth/oauth/initiate`: `oidc:<id>`.
    pub provider: String,
    /// Escopos pedidos.
    pub scopes: Vec<String>,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Cofre do segredo.
    pub vault_id: String,
    /// `true` quando o cofre ainda espera a aprovação do dono para liberar o
    /// segredo ao `iam`. Só vem na resposta da gravação.
    pub vault_pending: bool,
}

/// Lista de IdPs do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamIdpListDto {
    /// IdPs, por nome.
    pub items: Vec<IamIdpDto>,
}

string_enum! {
    /// Situação do login da pessoa do membro: só documenta os
    /// valores, o fio é texto.
    pub enum IamLoginState {
        None = "none",
        Invited = "invited",
        Active = "active",
        Inactive = "inactive",
        Blocked = "blocked",
        Deleted = "deleted",
    }
}

string_enum! {
    /// Estado civil: só documenta os valores, o fio é texto.
    pub enum IamMaritalStatus {
        Single = "single",
        Married = "married",
        Divorced = "divorced",
        Widowed = "widowed",
        StableUnion = "stable_union",
    }
}

string_enum! {
    /// Estado civil, como sai na leitura: só documenta os valores, o
    /// fio é texto. `unspecified` é o valor de quem ainda não preencheu.
    pub enum IamMaritalStatusOrUnspecified {
        Single = "single",
        Married = "married",
        Divorced = "divorced",
        Widowed = "widowed",
        StableUnion = "stable_union",
        Unspecified = "unspecified",
    }
}

/// Acesso efetivo de uma pessoa: o que ela pode fazer, de onde veio cada
/// permissão e as unidades que alcança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberAccessDto {
    /// Grupos da pessoa.
    pub group_ids: Vec<String>,
    /// Vínculo (membro) da pessoa.
    pub member_id: String,
    /// Organização do vínculo.
    pub organization_id: String,
    /// Permissões efetivas.
    pub permissions: Vec<IamAccessGrantDto>,
    /// Times da pessoa.
    pub team_ids: Vec<String>,
    /// Alcance: unidades diretas, de grupo e de time, com as descendentes. No
    /// máximo 5000.
    pub unit_ids: Vec<String>,
    /// `true` quando o alcance passou de 5000 e `unit_ids` foi cortada.
    pub unit_ids_truncated: bool,
}

/// Membro enriquecido para a tela de administração: pessoa, login e cargos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberDetailDto {
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// ID do vínculo.
    pub id: String,
    /// Situação do login da pessoa: `none` (sem login), `invited` (convite
    /// mandado, senha ainda não criada) ou o status do usuário (`active`,
    /// `inactive`, `blocked`, `deleted`).
    pub login_state: IamLoginState,
    /// E-mail ativo mais antigo da pessoa (vazio se não houver).
    pub person_email: String,
    /// Pessoa do cadastro.
    pub person_id: String,
    /// Nome de exibição da pessoa.
    pub person_name: String,
    /// Primeiro cargo do membro (vazio se nenhum); a lista completa está em `roles`.
    pub role_id: String,
    /// Nome do primeiro cargo (vazio se nenhum).
    pub role_name: String,
    /// Todos os cargos do membro, do mais antigo ao mais novo.
    pub roles: Vec<IamMemberRoleRefDto>,
    /// Estado do vínculo: `invited`, `active`, `suspended` ou `removed`.
    pub status: IamMembershipStatus,
    /// Usuário (login) da pessoa; vazio se ela não tem login.
    pub user_id: String,
}

/// Membros enriquecidos de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberDetailListDto {
    /// Os membros desta página.
    pub members: Vec<IamMemberDetailDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for IamMemberDetailListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IamMemberDetailListDto {
    type Item = IamMemberDetailDto;
    fn into_items(self) -> Vec<IamMemberDetailDto> {
        self.members
    }
}

/// Vínculo (membro) de uma pessoa com uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberDto {
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// ID do vínculo.
    pub id: String,
    /// Organização do vínculo (só leitura).
    pub organization_id: String,
    /// Pessoa do cadastro.
    pub person_id: String,
    /// Estado do vínculo: `invited`, `active`, `suspended` ou `removed`.
    pub status: IamMembershipStatus,
    /// Tenant do vínculo (só leitura).
    pub tenant_id: String,
    /// Última alteração, instante RFC 3339 UTC; `null` quando nunca foi alterado.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Membros de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberListDto {
    /// Os membros desta página.
    pub members: Vec<IamMemberDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for IamMemberListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IamMemberListDto {
    type Item = IamMemberDto;
    fn into_items(self) -> Vec<IamMemberDto> {
        self.members
    }
}

/// Atribuição de cargo a um membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberRoleDto {
    /// Atribuição, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// ID da atribuição.
    pub id: String,
    /// Membro.
    pub member_id: String,
    /// Cargo atribuído.
    pub role_id: String,
}

/// Cargos atribuídos a um membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberRoleListDto {
    /// As atribuições.
    pub roles: Vec<IamMemberRoleDto>,
}

/// Cargo atribuído a um membro, já com o nome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberRoleRefDto {
    /// ID do cargo.
    pub role_id: String,
    /// Nome do cargo.
    pub role_name: String,
}

/// Associação de um membro a uma unidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberUnitDto {
    /// Associação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// ID da associação.
    pub id: String,
    /// Membro.
    pub member_id: String,
    /// Unidade.
    pub unit_id: String,
}

/// Unidades associadas a um membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMemberUnitListDto {
    /// As associações.
    pub units: Vec<IamMemberUnitDto>,
}

string_enum! {
    /// Estado do vínculo de membro: só documenta os valores, o fio é texto.
    pub enum IamMembershipStatus {
        Invited = "invited",
        Active = "active",
        Suspended = "suspended",
        Removed = "removed",
    }
}

/// Vínculo de quem chama na organização, com as ações efetivas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamMyMembershipDto {
    /// Nome de exibição de quem chama; vazio quando não foi possível resolver.
    pub display_name: String,
    /// ID do vínculo; vazio quando quem chama não é membro ativo da organização.
    pub member_id: String,
    /// Ações efetivas (ex.: `member.read`). A interface usa para esconder
    /// controles; a API revalida a cada operação.
    pub permissions: Vec<String>,
    /// Estado do vínculo: `invited`, `active`, `suspended` ou `removed`;
    /// vazio quando quem chama não é membro da organização.
    pub status: IamMyMembershipStatus,
}

string_enum! {
    /// Estado do vínculo de quem chama: só documenta os valores, o fio
    /// é texto. Vazio quando quem chama não é membro da organização.
    pub enum IamMyMembershipStatus {
        Invited = "invited",
        Active = "active",
        Suspended = "suspended",
        Removed = "removed",
        Empty = "",
    }
}

string_enum! {
    /// Situação de acesso da organização: só documenta os valores,
    /// o fio é texto.
    pub enum IamOrgAccessStatus {
        Active = "active",
        BlockedByJustice = "blocked_by_justice",
        BlockedByOrganization = "blocked_by_organization",
    }
}

string_enum! {
    /// Situação de cobrança da organização: só documenta os
    /// valores, o fio é texto.
    pub enum IamOrgBillingStatus {
        Paid = "paid",
        Unpaid = "unpaid",
        Suspended = "suspended",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Tipo da organização: só documenta os valores, o fio é texto.
    pub enum IamOrgKind {
        Headquarters = "headquarters",
        Branch = "branch",
        Franchise = "franchise",
        Other = "other",
    }
}

string_enum! {
    /// Estado da organização: só documenta os valores, o fio é texto.
    pub enum IamOrgStatus {
        Inactive = "inactive",
        Active = "active",
        Blocked = "blocked",
        Deleted = "deleted",
    }
}

/// Body de `PUT /v1/iam/themes/organization`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct IamOrganizationAppearanceBody {
    /// `{name?, logo?: {light, dark?, alt?}, favicon?, tokens?}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand: Option<Value>,
    /// Template da organização, entre os liberados. Ausente ou vazio: segue o
    /// tema do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub template: Nullable<String>,
}

impl IamOrganizationAppearanceBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            brand: None,
            template: Nullable::Absent,
        }
    }

    /// Preenche `brand`.
    #[must_use]
    #[inline]
    pub fn brand(mut self, brand: Value) -> Self {
        self.brand = Some(brand);
        self
    }

    /// Preenche `template`.
    #[must_use]
    #[inline]
    pub fn template(mut self, template: impl Into<Nullable<String>>) -> Self {
        self.template = template.into();
        self
    }
}

/// Camada de aparência da organização ativa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamOrganizationAppearanceDto {
    /// `{name?, logo?: {light, dark?, alt?}, favicon?, tokens?}`.
    pub brand: Value,
    /// Organização dona (Snowflake, em string).
    pub organization_id: String,
    /// Template da organização. `null`: segue o tema do tenant.
    pub template: Option<String>,
    /// Última gravação (RFC 3339 UTC).
    pub updated_at: DateTime<Utc>,
}

/// Lista de organizações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamOrganizationListDto {
    /// As organizações.
    pub organizations: Vec<IamOrganizationSummaryDto>,
}

/// Organização (empresa) do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamOrganizationSummaryDto {
    /// Situação de acesso: `active`, `blocked_by_justice` ou
    /// `blocked_by_organization`.
    pub access_status: IamOrgAccessStatus,
    /// Situação de cobrança: `paid`, `unpaid`, `suspended` ou `canceled`.
    pub billing_status: IamOrgBillingStatus,
    /// E-mail de contato (pode ser vazio).
    pub contact_mail: String,
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Nome de exibição.
    pub display_name: String,
    /// CNPJ ou CPF da organização (pode ser vazio).
    pub document: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Tipo: `headquarters`, `branch`, `franchise` ou `other`.
    pub org_kind: IamOrgKind,
    /// Organização mãe; vazio na raiz.
    pub parent_organization_id: String,
    /// Estado da organização: `inactive`, `active`, `blocked` ou `deleted`.
    pub status: IamOrgStatus,
    /// Tenant dono da organização (só leitura).
    pub tenant_id: String,
    /// Última alteração, instante RFC 3339 UTC; `null` quando nunca foi alterado.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista de unidades de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamOrganizationUnitListDto {
    /// As unidades.
    pub units: Vec<IamOrganizationUnitSummaryDto>,
}

/// Unidade (área) de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamOrganizationUnitSummaryDto {
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Descrição (pode ser vazia).
    pub description: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Nome de exibição.
    pub name: String,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// Unidade mãe; vazio na raiz.
    pub parent_unit_id: String,
    /// Última alteração, instante RFC 3339 UTC; `null` quando nunca foi alterado.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Catálogo de ações concedíveis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamPermissionCatalogDto {
    /// As ações.
    pub permissions: Vec<IamPermissionCatalogEntryDto>,
}

/// Ação concedível do catálogo da plataforma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamPermissionCatalogEntryDto {
    /// Ação (ex.: `member.read`).
    pub action: String,
    /// Descrição legível da ação.
    pub description: String,
}

string_enum! {
    /// Alcance de uma permissão: só documenta os valores, o fio é texto.
    pub enum IamPermissionScope {
        Own = "own",
        Team = "team",
        All = "all",
    }
}

string_enum! {
    /// Nível de onde veio a configuração de cadastro de pessoas: só
    /// documenta os valores, o fio é texto.
    pub enum IamPersonSettingsScope {
        Organization = "organization",
        Tenant = "tenant",
    }
}

string_enum! {
    /// Tipo de pessoa: só documenta os valores, o fio é texto.
    pub enum IamPersonType {
        Individual = "individual",
        Legal = "legal",
    }
}

string_enum! {
    /// Tipo de pessoa, como sai na leitura: só documenta os valores, o
    /// fio é texto.
    pub enum IamPersonTypeOrUnspecified {
        Individual = "individual",
        Legal = "legal",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Tipo de telefone: só documenta os valores, o fio é texto.
    pub enum IamPhoneType {
        Mobile = "mobile",
        Home = "home",
        Work = "work",
    }
}

string_enum! {
    /// Tipo de telefone, como sai na leitura: só documenta os valores, o
    /// fio é texto.
    pub enum IamPhoneTypeOrUnspecified {
        Mobile = "mobile",
        Home = "home",
        Work = "work",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Tipo de chave Pix: só documenta os valores, o fio é texto.
    pub enum IamPixKeyType {
        Random = "random",
        Email = "email",
        Phone = "phone",
        Document = "document",
    }
}

string_enum! {
    /// Tipo de chave Pix, como sai na leitura: só documenta os valores, o
    /// fio é texto.
    pub enum IamPixKeyTypeOrUnspecified {
        Random = "random",
        Email = "email",
        Phone = "phone",
        Document = "document",
        Unspecified = "unspecified",
    }
}

/// Usuário resolvido para exibição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamResolvedUserDto {
    /// Nome de exibição da pessoa.
    pub display_name: String,
    /// Pessoa do cadastro do usuário.
    pub person_id: String,
    /// ID do usuário.
    pub user_id: String,
}

/// Usuários resolvidos; ids de fora do tenant não voltam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamResolvedUserListDto {
    /// Os usuários resolvidos.
    pub users: Vec<IamResolvedUserDto>,
}

/// Cargo enriquecido: os campos do cargo, a contagem de membros e as permissões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamRoleDetailDto {
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Descrição (pode ser vazia).
    pub description: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Nome de exibição.
    pub name: String,
    /// Organização do cargo.
    pub organization_id: String,
    /// Tenant dono do cargo.
    pub tenant_id: String,
    /// Última alteração, instante RFC 3339 UTC; `null` quando nunca foi alterado.
    pub updated_at: Option<DateTime<Utc>>,
    /// Membros com este cargo.
    #[serde(with = "crate::wire::exact")]
    pub member_count: i64,
    /// Permissões do cargo.
    pub permissions: Vec<IamRolePermissionDto>,
}

/// Cargos enriquecidos de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamRoleDetailListDto {
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
    /// Os cargos desta página.
    pub roles: Vec<IamRoleDetailDto>,
}

impl crate::Page for IamRoleDetailListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IamRoleDetailListDto {
    type Item = IamRoleDetailDto;
    fn into_items(self) -> Vec<IamRoleDetailDto> {
        self.roles
    }
}

/// Lista de cargos de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamRoleListDto {
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
    /// Os cargos desta página.
    pub roles: Vec<IamRoleSummaryDto>,
}

impl crate::Page for IamRoleListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IamRoleListDto {
    type Item = IamRoleSummaryDto;
    fn into_items(self) -> Vec<IamRoleSummaryDto> {
        self.roles
    }
}

/// Permissão concedida a um cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamRolePermissionDto {
    /// Ação concedida (ex.: `member.read`).
    pub action: String,
    /// Condição ABAC, como objeto JSON; `null` quando não há refinamento.
    pub conditions: Option<Map<String, Value>>,
    /// Concessão, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// ID da concessão.
    pub id: String,
    /// Cargo.
    pub role_id: String,
    /// Alcance: `own`, `team` ou `all`.
    pub scope: IamPermissionScope,
}

/// Permissões de um cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamRolePermissionListDto {
    /// As permissões.
    pub permissions: Vec<IamRolePermissionDto>,
}

/// Cargo (papel) com um conjunto de permissões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamRoleSummaryDto {
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Descrição (pode ser vazia).
    pub description: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Nome de exibição.
    pub name: String,
    /// Organização do cargo.
    pub organization_id: String,
    /// Tenant dono do cargo.
    pub tenant_id: String,
    /// Última alteração, instante RFC 3339 UTC; `null` quando nunca foi alterado.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Regra de entrada pelo IdP do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamSsoPolicyDto {
    /// Cargo da criação na hora; vazio quando desligada.
    pub jit_role_id: String,
    /// Conta que segue entrando com senha com a regra ligada; vazio com ela
    /// desligada.
    pub recovery_user_id: String,
    /// `true` quando só o IdP do tenant abre sessão.
    pub sso_only: bool,
    /// Última gravação (RFC 3339); `null` quando nunca gravada.
    pub updated_at: Option<DateTime<Utc>>,
    /// Quem gravou por último; vazio quando nunca gravada.
    pub updated_by: String,
}

/// IDs de uma sub-árvore (organizações ou unidades).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamSubtreeDto {
    /// Os IDs da sub-árvore.
    pub ids: Vec<String>,
}

/// Página de times da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamTeamPageDto {
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
    /// Os times desta página.
    pub teams: Vec<IamGroupSummaryDto>,
}

impl crate::Page for IamTeamPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IamTeamPageDto {
    type Item = IamGroupSummaryDto;
    fn into_items(self) -> Vec<IamGroupSummaryDto> {
        self.teams
    }
}

/// O conteúdo editável de um tema.
///
/// `brand`, `tokens`, `messages` e `translations` são objetos na forma do
/// contrato de tema, conferida pelo `iam` antes de gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamThemeContentBody {
    /// `{name?, logo?: {light, dark?}, favicon?}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand: Option<Value>,
    /// Template do catálogo liberado para o tenant (`default`, `aurora`...).
    pub layout: String,
    /// `{"auth.login.title"?, "auth.login.subtitle"?}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Value>,
    /// De 1 a 60 caracteres, único no tenant (sem caixa nem acento).
    pub name: String,
    /// `{light?, dark?, radius?, font?}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<Value>,
    /// `{"pt-BR"?: messages, "en-US"?: messages}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translations: Option<Value>,
}

impl IamThemeContentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(layout: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            layout: layout.into(),
            name: name.into(),
            brand: None,
            messages: None,
            tokens: None,
            translations: None,
        }
    }

    /// Preenche `brand`.
    #[must_use]
    #[inline]
    pub fn brand(mut self, brand: Value) -> Self {
        self.brand = Some(brand);
        self
    }

    /// Preenche `messages`.
    #[must_use]
    #[inline]
    pub fn messages(mut self, messages: Value) -> Self {
        self.messages = Some(messages);
        self
    }

    /// Preenche `tokens`.
    #[must_use]
    #[inline]
    pub fn tokens(mut self, tokens: Value) -> Self {
        self.tokens = Some(tokens);
        self
    }

    /// Preenche `translations`.
    #[must_use]
    #[inline]
    pub fn translations(mut self, translations: Value) -> Self {
        self.translations = Some(translations);
        self
    }
}

/// Um tema do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamThemeDto {
    /// `{name?, logo?: {light, dark?}, favicon?}`.
    pub brand: Value,
    /// Criação (RFC 3339 UTC).
    pub created_at: DateTime<Utc>,
    /// `th_` + 12 caracteres `[a-z0-9]`.
    pub id: String,
    /// Template do catálogo.
    pub layout: String,
    /// Textos da tela de entrar na língua padrão.
    pub messages: Value,
    /// Nome que o painel mostra.
    pub name: String,
    /// `{light?, dark?, radius?, font?}`.
    pub tokens: Value,
    /// Os mesmos textos por língua.
    pub translations: Value,
    /// Última gravação (RFC 3339 UTC).
    pub updated_at: DateTime<Utc>,
}

/// Body das escritas que só levam a versão (`activate`, `deactivate`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamThemeVersionBody {
    /// A `version` do documento que quem grava leu. Diferente da atual: `409`.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
}

impl IamThemeVersionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64) -> Self {
        Self { expected_version }
    }
}

/// Documento de temas do tenant, devolvido inteiro por toda escrita.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IamThemesDocumentDto {
    /// Tema ativo. `null`: vale o tema do site.
    pub active_id: Option<String>,
    /// Templates que o tenant pode usar.
    pub allowed_templates: Vec<String>,
    /// Tenant dono (Snowflake, em string).
    pub tenant_id: String,
    /// O tema que a escrita criou (create e duplicate). `null` nas demais.
    pub theme_id: Option<String>,
    /// Temas em ordem de criação (no máximo 30).
    pub themes: Vec<IamThemeDto>,
    /// Sobe a cada gravação; `0` quando o tenant nunca gravou tema.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Body de `POST /v1/iam/idps` e `PUT /v1/iam/idps/{id}`.
///
/// A forma de cada campo (URL do emissor, domínios, claims) é regra do
/// `iam`; aqui só os tetos de tamanho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IdpBody {
    /// Client id registrado no IdP.
    pub client_id: String,
    /// Referência do segredo no cofre, só `{{ secrets.NOME }}`, nunca o valor.
    pub client_secret_ref: String,
    /// Nome no botão da tela de entrada, ex.: `Acme SSO`.
    pub display_name: String,
    /// Claim do e-mail no id_token. Vazio = `email`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_claim: Option<String>,
    /// Domínios de e-mail atendidos. Cada um precisa ser um domínio de login
    /// provado e vivo do tenant, ou subdomínio dele: sem isso o cadastro
    /// responde 422 (pentest 0043 #12), e o IdP que perdeu a prova
    /// sai da tela de entrada e não completa o login.
    pub email_domains: Vec<String>,
    /// `false` guarda o cadastro sem oferecer o IdP na entrada.
    pub enabled: bool,
    /// Emissor OIDC (`https://...`). A descoberta lê
    /// `<issuer>/.well-known/openid-configuration`.
    pub issuer: String,
    /// Claim do nome no id_token. Vazio = `name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_claim: Option<String>,
    /// Escopos pedidos. Vazio = `openid email profile`; `openid` entra sempre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    /// Cofre que guarda o segredo do cliente (Snowflake, em string).
    pub vault_id: String,
}

impl IdpBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: IdpBodyRequired) -> Self {
        Self {
            client_id: required.client_id,
            client_secret_ref: required.client_secret_ref,
            display_name: required.display_name,
            email_domains: required.email_domains,
            enabled: required.enabled,
            issuer: required.issuer,
            vault_id: required.vault_id,
            email_claim: None,
            name_claim: None,
            scopes: None,
        }
    }

    /// Preenche `email_claim`.
    #[must_use]
    #[inline]
    pub fn email_claim(mut self, email_claim: impl Into<String>) -> Self {
        self.email_claim = Some(email_claim.into());
        self
    }

    /// Preenche `name_claim`.
    #[must_use]
    #[inline]
    pub fn name_claim(mut self, name_claim: impl Into<String>) -> Self {
        self.name_claim = Some(name_claim.into());
        self
    }

    /// Preenche `scopes`.
    #[must_use]
    #[inline]
    pub fn scopes(mut self, scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.scopes = Some(scopes.into_iter().map(Into::into).collect());
        self
    }
}

/// Campos obrigatórios de [`IdpBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct IdpBodyRequired {
    /// Client id registrado no IdP.
    pub client_id: String,
    /// Referência do segredo no cofre, só `{{ secrets.NOME }}`, nunca o valor.
    pub client_secret_ref: String,
    /// Nome no botão da tela de entrada, ex.: `Acme SSO`.
    pub display_name: String,
    /// Domínios de e-mail atendidos. Cada um precisa ser um domínio de login
    /// provado e vivo do tenant, ou subdomínio dele: sem isso o cadastro
    /// responde 422 (pentest 0043 #12), e o IdP que perdeu a prova
    /// sai da tela de entrada e não completa o login.
    pub email_domains: Vec<String>,
    /// `false` guarda o cadastro sem oferecer o IdP na entrada.
    pub enabled: bool,
    /// Emissor OIDC (`https://...`). A descoberta lê
    /// `<issuer>/.well-known/openid-configuration`.
    pub issuer: String,
    /// Cofre que guarda o segredo do cliente (Snowflake, em string).
    pub vault_id: String,
}

/// Body de `POST /v1/persons/{person_id}/login-invite`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InviteBody {
    /// E-mail que vira o login da pessoa e recebe o link.
    pub email: String,
}

impl InviteBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
        }
    }
}

/// Corpo da troca de API key por token de sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueApiKeySessionBody {
    /// A chave bruta `fz_…`. Vai no corpo, e não em `Authorization`, porque
    /// aqui ela é **credencial de login**, não portador de sessão.
    pub api_key: Secret,
}

impl IssueApiKeySessionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(api_key: impl Into<Secret>) -> Self {
        Self {
            api_key: api_key.into(),
        }
    }
}

/// Body de `POST /v1/iam/cache-grants`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueCacheGrantBody {
    /// Id do aparelho registrado.
    pub device_id: String,
}

impl IssueCacheGrantBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(device_id: impl Into<String>) -> Self {
        Self {
            device_id: device_id.into(),
        }
    }
}

/// Município do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocationCityDto {
    /// Código IBGE do município (`cMun` da NF-e). Vazio fora do Brasil.
    pub ibge_code: String,
    /// Nome do município.
    pub name: String,
}

/// Municípios da UF, ordenados por nome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocationCityListDto {
    /// Municípios. UF desconhecida devolve lista vazia.
    pub cities: Vec<LocationCityDto>,
}

/// Endereço de um código postal. Campo que o provedor não sabe vem vazio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocationPostalAddressDto {
    /// Município.
    pub city: String,
    /// Código IBGE do município.
    pub ibge_code: String,
    /// Bairro.
    pub neighborhood: String,
    /// Código postal normalizado.
    pub postal_code: String,
    /// Sigla da UF.
    pub state: String,
    /// Logradouro.
    pub street: String,
}

/// Estado (UF) do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocationStateDto {
    /// Sigla (ex.: `PR`).
    pub acronym: String,
    /// Código IBGE do estado (2 dígitos) no Brasil. Vazio nos demais países.
    pub code: String,
    /// Nome do estado.
    pub name: String,
}

/// Estados do país pedido, ordenados por sigla.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocationStateListDto {
    /// Estados. País desconhecido devolve lista vazia.
    pub states: Vec<LocationStateDto>,
}

/// Body de `PUT /v1/iam/domains/login-domain-only`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginDomainOnlyBody {
    /// Liga (`true`) ou desliga a trava.
    pub enabled: bool,
}

impl LoginDomainOnlyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }
}

/// Estado da trava depois da gravação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginDomainOnlyDto {
    /// Valor gravado.
    pub enabled: bool,
}

/// Convite de login mandado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginInviteSentDto {
    /// E-mail que virou o login e recebeu o link.
    pub email: String,
    /// Validade do link, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_seconds: i64,
    /// Usuário criado para a pessoa (o login), ainda sem senha.
    pub user_id: String,
}

/// Link de redefinição de senha mandado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginPasswordResetSentDto {
    /// E-mail que recebeu o link.
    pub email: String,
    /// Validade do link, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_seconds: i64,
}

/// Body de `POST /v1/members`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemberCreateBody {
    /// ID Snowflake da organização na qual a pessoa será membro. Deve pertencer
    /// ao tenant da sessão. Obrigatório. Máximo 64 chars.
    pub organization_id: String,
    /// ID Snowflake da pessoa a ser vinculada como membro. Deve ser do tipo
    /// `"individual"` ou `"legal"` e pertencer ao mesmo tenant. Obrigatório.
    pub person_id: String,
    /// Status inicial do membro: `invited`, `active`, `suspended` ou `removed`. Vazio = `invited`, que ocupa licença como `active`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<IamMembershipStatus>,
}

impl MemberCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(organization_id: impl Into<String>, person_id: impl Into<String>) -> Self {
        Self {
            organization_id: organization_id.into(),
            person_id: person_id.into(),
            status: None,
        }
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: IamMembershipStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// Corpo de `POST /v1/users/resolve`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MemberResolveUsersBody {
    /// IDs Snowflake dos usuários a resolver em `{ user_id, person_id,
    /// display_name }`. Escopados ao tenant da sessão. Vazio = lista vazia.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_ids: Option<Vec<String>>,
}

impl MemberResolveUsersBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { user_ids: None }
    }

    /// Preenche `user_ids`.
    #[must_use]
    #[inline]
    pub fn user_ids(mut self, user_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.user_ids = Some(user_ids.into_iter().map(Into::into).collect());
        self
    }
}

/// Body de `POST /v1/members/{member_id}/roles`.
///
/// Atribui um role existente a um membro. O role deve pertencer ao mesmo
/// tenant. Atribuição repetida dá 409.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemberRoleBody {
    /// ID Snowflake do role a ser atribuído ao membro. Deve existir no mesmo
    /// tenant. Máximo 64 chars.
    pub role_id: String,
}

impl MemberRoleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(role_id: impl Into<String>) -> Self {
        Self {
            role_id: role_id.into(),
        }
    }
}

/// Body de `PATCH /v1/members/{member_id}/status`.
///
/// Atualiza o status de um membro sem alterar seus roles ou unidades.
/// Útil para suspender/reativar acesso de um usuário sem remover o vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemberStatusBody {
    /// Novo status do membro: `invited`, `active`, `suspended` ou `removed`. Mínimo 1 char; máximo 20.
    pub status: IamMembershipStatus,
}

impl MemberStatusBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: IamMembershipStatus) -> Self {
        Self { status }
    }
}

/// Body de `POST /v1/members/{member_id}/units`.
///
/// Associa um membro a uma unidade organizacional para refinar o escopo de suas
/// permissões. A unidade deve pertencer à mesma organização do membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemberUnitBody {
    /// ID Snowflake da unidade organizacional. Deve pertencer à organização
    /// do membro. Máximo 64 chars.
    pub unit_id: String,
}

impl MemberUnitBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(unit_id: impl Into<String>) -> Self {
        Self {
            unit_id: unit_id.into(),
        }
    }
}

/// Campos do corpo do token e da revogação, em formulário ou JSON.
///
/// Campo desconhecido é ignorado, como manda a RFC 6749 §3.2.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct OAuthForm {
    /// `client_secret_post`: só sem `Authorization: Basic`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub client_id: Nullable<String>,
    /// `client_secret_post`: só sem `Authorization: Basic`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub client_secret: Nullable<Secret>,
    /// Código recebido na autorização (`authorization_code`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<String>,
    /// Verificador PKCE (`authorization_code`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code_verifier: Nullable<String>,
    /// `authorization_code` ou `refresh_token`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub grant_type: Nullable<String>,
    /// O mesmo `redirect_uri` da autorização (`authorization_code`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub redirect_uri: Nullable<String>,
    /// `fzrt_...` a trocar (`refresh_token`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub refresh_token: Nullable<Secret>,
    /// Token a revogar (`/v1/oauth/revoke`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub token: Nullable<Secret>,
    /// `access_token` ou `refresh_token` (RFC 7009).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub token_type_hint: Nullable<String>,
}

impl OAuthForm {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            client_id: Nullable::Absent,
            client_secret: Nullable::Absent,
            code: Nullable::Absent,
            code_verifier: Nullable::Absent,
            grant_type: Nullable::Absent,
            redirect_uri: Nullable::Absent,
            refresh_token: Nullable::Absent,
            token: Nullable::Absent,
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

    /// Preenche `client_secret`.
    #[must_use]
    #[inline]
    pub fn client_secret(mut self, client_secret: impl Into<Nullable<Secret>>) -> Self {
        self.client_secret = client_secret.into();
        self
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<String>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `code_verifier`.
    #[must_use]
    #[inline]
    pub fn code_verifier(mut self, code_verifier: impl Into<Nullable<String>>) -> Self {
        self.code_verifier = code_verifier.into();
        self
    }

    /// Preenche `grant_type`.
    #[must_use]
    #[inline]
    pub fn grant_type(mut self, grant_type: impl Into<Nullable<String>>) -> Self {
        self.grant_type = grant_type.into();
        self
    }

    /// Preenche `redirect_uri`.
    #[must_use]
    #[inline]
    pub fn redirect_uri(mut self, redirect_uri: impl Into<Nullable<String>>) -> Self {
        self.redirect_uri = redirect_uri.into();
        self
    }

    /// Preenche `refresh_token`.
    #[must_use]
    #[inline]
    pub fn refresh_token(mut self, refresh_token: impl Into<Nullable<Secret>>) -> Self {
        self.refresh_token = refresh_token.into();
        self
    }

    /// Preenche `token`.
    #[must_use]
    #[inline]
    pub fn token(mut self, token: impl Into<Nullable<Secret>>) -> Self {
        self.token = token.into();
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

/// Resposta de token (RFC 6749 §5.1), com a instalação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthTokenDto {
    /// `fzat_...`, vale `expires_in` segundos e não desliza.
    pub access_token: Secret,
    /// Segundos de validade do `access_token`.
    pub expires_in: i32,
    /// Instalação (Snowflake, em string).
    pub installation_id: String,
    /// Organização da instalação (Snowflake, em string).
    pub organization_id: String,
    /// `fzrt_...`, rotativo: cada uso devolve outro.
    pub refresh_token: Secret,
    /// Escopos concedidos, separados por espaço.
    pub scope: String,
    /// Tenant da instalação (Snowflake, em string).
    pub tenant_id: String,
    /// Sempre `Bearer`.
    pub token_type: OAuthTokenType,
}

string_enum! {
    /// Tipo do token (RFC 6749): só documenta o valor, o fio é texto.
    pub enum OAuthTokenType {
        Bearer = "Bearer",
    }
}

/// Corpo de `POST /v1/partner/verifications/{id}/check`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerCheckVerificationDto {
    /// Codigo de 6 digitos.
    pub code: String,
}

impl PartnerCheckVerificationDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

/// Corpo de `POST /v1/partner/organizations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerCreateOrganizationDto {
    /// E-mail de contato da organizacao.
    pub contact_mail: String,
    /// Nome da organizacao, 1-120.
    pub display_name: String,
    /// CPF ou CNPJ (inclusive alfanumerico), com ou sem mascara.
    pub document: String,
    /// Referencia do parceiro, `[A-Za-z0-9_-]`, 1-100. Chave da idempotencia.
    pub external_ref: String,
    /// Dono.
    pub owner: PartnerOwnerDto,
    /// Aceite dos termos.
    pub terms: PartnerTermsDto,
}

impl PartnerCreateOrganizationDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: PartnerCreateOrganizationDtoRequired) -> Self {
        Self {
            contact_mail: required.contact_mail,
            display_name: required.display_name,
            document: required.document,
            external_ref: required.external_ref,
            owner: required.owner,
            terms: required.terms,
        }
    }
}

/// Campos obrigatórios de [`PartnerCreateOrganizationDto`].
#[derive(Debug, Clone, PartialEq)]
pub struct PartnerCreateOrganizationDtoRequired {
    /// E-mail de contato da organizacao.
    pub contact_mail: String,
    /// Nome da organizacao, 1-120.
    pub display_name: String,
    /// CPF ou CNPJ (inclusive alfanumerico), com ou sem mascara.
    pub document: String,
    /// Referencia do parceiro, `[A-Za-z0-9_-]`, 1-100. Chave da idempotencia.
    pub external_ref: String,
    /// Dono.
    pub owner: PartnerOwnerDto,
    /// Aceite dos termos.
    pub terms: PartnerTermsDto,
}

/// Resposta da criacao: `201` quando criou, `200` na repeticao identica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerCreatedOrganizationDto {
    /// `true` quando este pedido criou; `false` na repeticao.
    pub created: bool,
    /// Segundos de validade do convite enviado agora; `null` quando nenhum
    /// convite saiu neste pedido.
    #[serde(default, with = "crate::wire::exact")]
    pub login_invite_expires_in: Option<i64>,
    /// Membro do dono, com o papel de dono.
    pub member_id: String,
    /// Organizacao (Snowflake, em string).
    pub organization_id: String,
    /// Pessoa do dono.
    pub person_id: String,
    /// Login do dono; `null` se o convite nao saiu (repita o pedido).
    pub user_id: Option<String>,
}

/// Corpo de `PUT /v1/partner/organizations/{id}/modules`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerGrantModulesDto {
    /// Modulos a ligar, dentro do teto da credencial. So acrescenta.
    pub modules: Vec<String>,
}

impl PartnerGrantModulesDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(modules: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            modules: modules.into_iter().map(Into::into).collect(),
        }
    }
}

/// Instalacao do aplicativo do parceiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerInstallationDto {
    /// Instalacao.
    pub installation_id: String,
    /// Escopos concedidos.
    pub scopes: Vec<String>,
    /// `active` ou `revoked`.
    pub status: AppInstallationStatus,
}

/// Modulo ligado na organizacao, patrocinado pelo tenant do parceiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerModuleDto {
    /// Chave do modulo.
    pub module_key: String,
    /// Tenant que patrocina (o do parceiro).
    pub sponsor_tenant_id: String,
    /// `active` ou `suspended`.
    pub status: PartnerModuleStatus,
    /// Inicio da vigencia, RFC 3339.
    pub valid_from: String,
    /// Fim da vigencia, RFC 3339; `null` sem fim.
    pub valid_until: Option<String>,
}

string_enum! {
    /// Situação do módulo na organização: só documenta os valores, o fio é texto.
    pub enum PartnerModuleStatus {
        Active = "active",
        Suspended = "suspended",
    }
}

/// Modulos da organizacao depois da concessao.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerModulesDto {
    /// Todos os modulos da organizacao.
    pub modules: Vec<PartnerModuleDto>,
}

/// Estado da organizacao criada pelo parceiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerOrganizationDto {
    /// Criacao, RFC 3339.
    pub created_at: String,
    /// Nome.
    pub display_name: String,
    /// Referencia do parceiro.
    pub external_ref: String,
    /// Instalacao do aplicativo do parceiro, se houver.
    pub installation: Option<PartnerInstallationDto>,
    /// Modulos ligados, com estado, vigencia e patrocinador.
    pub module_grants: Vec<PartnerModuleDto>,
    /// Chaves dos modulos ligados pelo parceiro (as mesmas de
    /// `module_grants`).
    pub modules: Vec<String>,
    /// Organizacao.
    pub organization_id: String,
    /// `pending` (convite nao aceito) ou `active`; `null` sem login.
    pub owner_login: Option<String>,
}

/// Dono da organizacao criada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerOwnerDto {
    /// E-mail que recebe o convite de acesso.
    pub email: String,
    /// Nome do dono.
    pub name: String,
    /// Telefone em E.164 (`+5511999998888`).
    pub phone: String,
}

impl PartnerOwnerDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        email: impl Into<String>,
        name: impl Into<String>,
        phone: impl Into<String>,
    ) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            phone: phone.into(),
        }
    }
}

/// Corpo da preinstalacao.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerPreinstallDto {
    /// Escopos pedidos, dentro do teto da credencial.
    pub scopes: Vec<String>,
}

impl PartnerPreinstallDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            scopes: scopes.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo de `POST /v1/partner/verifications`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerSendVerificationDto {
    /// `email`, `sms` ou `whatsapp`. Hoje so `email` existe; os outros
    /// respondem `422` `channel_unavailable`.
    pub channel: String,
    /// E-mail ou telefone em E.164.
    pub destination: String,
    /// So `signup`; vazio vale `signup`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
}

impl PartnerSendVerificationDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(channel: impl Into<String>, destination: impl Into<String>) -> Self {
        Self {
            channel: channel.into(),
            destination: destination.into(),
            purpose: None,
        }
    }

    /// Preenche `purpose`.
    #[must_use]
    #[inline]
    pub fn purpose(mut self, purpose: impl Into<String>) -> Self {
        self.purpose = Some(purpose.into());
        self
    }
}

/// Aceite dos termos pelo dono, colhido pelo parceiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerTermsDto {
    /// Momento do aceite, RFC 3339.
    pub accepted_at: String,
    /// IP de quem aceitou.
    pub ip: String,
    /// Versao dos termos aceita.
    pub version: String,
}

impl PartnerTermsDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        accepted_at: impl Into<String>,
        ip: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        Self {
            accepted_at: accepted_at.into(),
            ip: ip.into(),
            version: version.into(),
        }
    }
}

/// Tokens da preinstalacao, no formato de `/v1/oauth/token`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerTokenDto {
    /// `fzat_...`.
    pub access_token: Secret,
    /// Segundos de validade do `access_token`.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Instalacao (Snowflake, em string).
    pub installation_id: String,
    /// Organizacao (Snowflake, em string).
    pub organization_id: String,
    /// `fzrt_...`, rotativo. Uma nova preinstalacao revoga o anterior.
    pub refresh_token: Secret,
    /// Escopos concedidos, separados por espaco.
    pub scope: String,
    /// Tenant (Snowflake, em string).
    pub tenant_id: String,
    /// Sempre `Bearer`.
    pub token_type: OAuthTokenType,
}

string_enum! {
    /// Canal da verificação: só documenta os valores, o fio é texto.
    pub enum PartnerVerificationChannel {
        Email = "email",
        Sms = "sms",
        Whatsapp = "whatsapp",
    }
}

/// Resultado da conferencia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerVerificationCheckedDto {
    /// Tentativas que sobram; `0` depois de acertar, vencer ou esgotar.
    pub attempts_left: i32,
    /// `true` so quando o codigo bateu agora (uso unico).
    pub verified: bool,
}

/// Verificacao enviada (`202`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartnerVerificationSentDto {
    /// Canal usado.
    pub channel: PartnerVerificationChannel,
    /// Segundos de validade do codigo (600).
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Verificacao (Snowflake, em string).
    pub verification_id: String,
}

/// Body de `PUT /v1/persons/{id}/additional-data`.
///
/// Os dados adicionais são um objeto JSON livre que quem opera o cadastro
/// preenche (o id da pessoa no sistema do cliente, o plano, a turma). A
/// plataforma não interpreta o conteúdo: ela o guarda, o devolve, e o Flow o
/// entrega junto com os fatos que nomeiam a pessoa (`subject.additional_data` e
/// `actor.additional_data` na condição, no template e no webhook).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonAdditionalDataBody {
    /// O objeto inteiro. A gravação SUBSTITUI o anterior; `{}` limpa tudo.
    ///
    /// Limites (conferidos pelo `iam`): 16 KiB serializado, seis níveis de
    /// aninhamento, 100 chaves na raiz e chaves de 1 a 64 caracteres.
    pub additional_data: Map<String, Value>,
}

impl PersonAdditionalDataBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(additional_data: Map<String, Value>) -> Self {
        Self { additional_data }
    }
}

/// Dados adicionais (campos livres) de uma pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonAdditionalDataDto {
    /// Objeto livre com os dados adicionais; vazio quando nada foi preenchido.
    pub additional_data: Map<String, Value>,
}

/// Endereços da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonAddressListDto {
    /// Endereços da pessoa.
    pub addresses: Vec<PersonAddressRecordDto>,
}

/// ── Endereços ──
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonAddressRecordDto {
    /// Tipo de endereço.
    ///
    /// Valores: `residential`, `commercial`, `billing`, `delivery`, `other`, `unspecified`.
    pub address_type: IamAddressTypeOrUnspecified,
    /// Cidade.
    pub city: String,
    /// Complemento (opcional).
    pub complement: String,
    /// País (ISO 3166-1 alpha-2).
    pub country: String,
    /// Snowflake do endereço (decimal string).
    pub id: String,
    /// Endereço principal da pessoa para este tipo.
    pub is_main: bool,
    /// Bairro.
    pub neighborhood: String,
    /// Número.
    pub number: String,
    /// Snowflake da pessoa (decimal string). Tabela-filha sem tenant_id próprio.
    pub person_id: String,
    /// CEP (sem formatação).
    pub postal_code: String,
    /// Estado (sigla UF).
    pub state: String,
    /// Logradouro.
    pub street: String,
}

/// Apelidos de uma pessoa: os cadastros fundidos nela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonAliasesDto {
    /// Os cadastros fundidos nesta pessoa.
    pub aliases: Vec<PersonSummaryDto>,
    /// A pessoa que respondeu (a sobrevivente, quando se pergunta por um id já
    /// fundido).
    pub person_id: String,
}

/// Uma conta bancária como o cliente a vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonBankAccount {
    /// Só os dois últimos dígitos e o dígito: `******78-9`.
    pub account_number_masked: String,
    /// `checking` ou `savings`.
    pub account_type: IamBankAccountType,
    /// Código COMPE do banco.
    pub bank_code: String,
    /// Agência.
    pub branch_number: String,
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Nome do titular.
    pub holder_name: String,
    /// Snowflake da conta.
    pub id: String,
    /// A conta de liquidação da pessoa.
    pub is_default: bool,
    /// Snowflake da pessoa.
    pub person_id: String,
}

/// Body de `POST /v1/persons/{person_id}/bank-accounts`. O documento do
/// titular não vem no corpo: é sempre o CPF ou CNPJ do cadastro da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonBankAccountAddBody {
    /// Dígito da conta (1 ou 2, `0-9` ou `X`).
    pub account_check_digit: String,
    /// Número da conta, sem dígito (1 a 13 dígitos).
    pub account_number: String,
    /// `checking` ou `savings`.
    pub account_type: IamBankAccountType,
    /// Código COMPE do banco, três dígitos (`001`).
    pub bank_code: String,
    /// Dígito da agência, quando o banco usa (`0-9` ou `X`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub branch_check_digit: Nullable<String>,
    /// Agência, sem dígito (1 a 5 dígitos).
    pub branch_number: String,
    /// Nome do titular; ausente usa o nome do cadastro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub holder_name: Nullable<String>,
    /// Torna esta a conta de liquidação. A primeira conta já nasce padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
}

impl PersonBankAccountAddBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        account_check_digit: impl Into<String>,
        account_number: impl Into<String>,
        account_type: IamBankAccountType,
        bank_code: impl Into<String>,
        branch_number: impl Into<String>,
    ) -> Self {
        Self {
            account_check_digit: account_check_digit.into(),
            account_number: account_number.into(),
            account_type,
            bank_code: bank_code.into(),
            branch_number: branch_number.into(),
            branch_check_digit: Nullable::Absent,
            holder_name: Nullable::Absent,
            is_default: None,
        }
    }

    /// Preenche `branch_check_digit`.
    #[must_use]
    #[inline]
    pub fn branch_check_digit(mut self, branch_check_digit: impl Into<Nullable<String>>) -> Self {
        self.branch_check_digit = branch_check_digit.into();
        self
    }

    /// Preenche `holder_name`.
    #[must_use]
    #[inline]
    pub fn holder_name(mut self, holder_name: impl Into<Nullable<String>>) -> Self {
        self.holder_name = holder_name.into();
        self
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: bool) -> Self {
        self.is_default = Some(is_default);
        self
    }
}

/// As contas bancárias da pessoa, a padrão primeiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonBankAccountList {
    /// Contas ativas.
    pub items: Vec<PersonBankAccount>,
}

/// Contato de cobrança e etiquetas gravados na pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonBillingProfileDto {
    /// E-mail que recebe boleto, link e nota; `null` = usa o padrão da pessoa.
    pub billing_email: Option<String>,
    /// WhatsApp que recebe boleto, link e nota, só dígitos com o país
    /// (`5511988887777`); `null` = usa o padrão da pessoa.
    pub billing_whatsapp: Option<String>,
    /// Etiquetas, minúsculas e sem repetição (`cliente de landing page`).
    pub tags: Vec<String>,
}

/// Body de `POST /v1/persons`.
///
/// Cria uma nova pessoa (física ou jurídica) no domínio de cadastro.
/// O `tenant_id` e o `organization_id` vêm da sessão - não são aceitos aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonCreateBody {
    /// Nome de exibição público da pessoa.
    ///
    /// Para PF: nome completo ou apelido (ex.: `"João da Silva"`).
    /// Para PJ: razão social curta ou nome fantasia (ex.: `"Acme Ltda"`).
    /// Mínimo 1 caractere; máximo 255.
    pub display_name: String,
    /// Documento da pessoa (CPF/CNPJ/estrangeiro). Opcional; reservado para
    /// fins fiscais futuros. Formato livre; máximo 63 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document: Nullable<String>,
    /// Discriminador do tipo de pessoa.
    ///
    /// Valores aceitos: `"individual"` (pessoa física) ou `"legal"` (pessoa jurídica).
    /// Qualquer outro valor retorna `422` no envelope.
    pub person_type: IamPersonType,
}

impl PersonCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(display_name: impl Into<String>, person_type: IamPersonType) -> Self {
        Self {
            display_name: display_name.into(),
            person_type,
            document: Nullable::Absent,
        }
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<Nullable<String>>) -> Self {
        self.document = document.into();
        self
    }
}

/// Cadastro completo de uma pessoa: o resumo, os contatos e os detalhes PF ou PJ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonDetailsDto {
    /// Endereços.
    pub addresses: Vec<PersonAddressRecordDto>,
    /// Para onde vão boleto, link e nota: o contato de cobrança, senão o
    /// padrão da pessoa.
    pub billing_contact: ResolvedBillingContactDto,
    /// Contato de cobrança gravado e etiquetas.
    pub billing_profile: PersonBillingProfileDto,
    /// E-mails.
    pub emails: Vec<PersonEmailRecordDto>,
    /// Detalhes de pessoa física; `null` em pessoa jurídica ou quando não preenchidos.
    pub individual_details: Option<PersonIndividualDetailsDto>,
    /// Detalhes de pessoa jurídica; `null` em pessoa física ou quando não preenchidos.
    pub legal_details: Option<PersonLegalDetailsDto>,
    /// A pessoa.
    pub person: PersonSummaryDto,
    /// Telefones.
    pub phones: Vec<PersonPhoneRecordDto>,
    /// Chaves Pix.
    pub pix_keys: Vec<PersonPixKeyRecordDto>,
}

/// Grupo de pessoas suspeitas de serem a mesma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonDuplicateGroupDto {
    /// Critério que juntou estas pessoas.
    ///
    /// Valores: `document`, `email`, `unspecified`.
    pub match_kind: IamDuplicateMatchKind,
    /// O valor que casou, normalizado (dígitos do documento, ou e-mail minúsculo).
    pub match_value: String,
    /// As pessoas do grupo, da mais antiga para a mais nova. A mais antiga é a
    /// sugestão natural de sobrevivente, nunca uma imposição.
    pub persons: Vec<PersonSummaryDto>,
}

/// Página de grupos suspeitos de duplicata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonDuplicateGroupPageDto {
    /// Os grupos desta página.
    pub groups: Vec<PersonDuplicateGroupDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for PersonDuplicateGroupPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PersonDuplicateGroupPageDto {
    type Item = PersonDuplicateGroupDto;
    fn into_items(self) -> Vec<PersonDuplicateGroupDto> {
        self.groups
    }
}

/// E-mails da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonEmailListDto {
    /// E-mails da pessoa.
    pub emails: Vec<PersonEmailRecordDto>,
}

/// ── Emails ──
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonEmailRecordDto {
    /// Endereço de email.
    pub email_address: String,
    /// Snowflake do email (decimal string).
    pub id: String,
    /// Email principal da pessoa.
    pub is_main: bool,
    /// Email verificado.
    pub is_verified: bool,
    /// Snowflake da pessoa (decimal string). Tabela-filha sem tenant_id próprio.
    pub person_id: String,
}

/// Body de `PUT /v1/persons/{id}/individual-details`.
///
/// Detalha uma pessoa física (nascimento, estado civil, PEP, gênero).
/// Operação upsert: cria os detalhes se não existirem; atualiza se já existirem.
/// O `person_id` é extraído da URL - não deve aparecer no corpo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonIndividualBody {
    /// Data de nascimento no formato ISO 8601 (`YYYY-MM-DD`, ex.: `"1990-06-15"`).
    /// Campo obrigatório. Data que não parseia dá 422.
    pub birth_date: NaiveDate,
    /// Identidade de gênero autodeclarada (texto livre).
    ///
    /// Distinto de `sex`: reflete a identidade social, não o registro oficial.
    /// Opcional. Máximo 100 chars.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gender: Nullable<String>,
    /// Indica se a pessoa é Politicamente Exposta (PEP), conforme legislação
    /// de compliance financeiro (BACEN/COAF). Obrigatório para KYC completo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_pep: Option<bool>,
    /// Estado civil da pessoa.
    ///
    /// Valores aceitos: `"single"` (solteiro), `"married"` (casado),
    /// `"divorced"` (divorciado), `"widowed"` (viúvo), `"stable_union"`
    /// (união estável). Valor desconhecido é recusado (`422`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub marital_status: Nullable<IamMaritalStatus>,
    /// Descrição do vínculo com cargo político que justifica o status PEP.
    ///
    /// Opcional. Relevante apenas quando `is_pep = true`. Máximo 500 chars.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pep_description: Nullable<String>,
    /// Sexo biológico da pessoa para fins de documentação oficial.
    ///
    /// Valores esperados: `"male"` ou `"female"`. Opcional. Máximo 10 chars.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sex: Nullable<String>,
    /// Nome social da pessoa (nome pelo qual é reconhecida socialmente).
    ///
    /// Opcional. Quando ausente ou `null`, a API preserva o valor anterior
    /// (no upsert) ou armazena string vazia (na criação inicial).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub social_name: Nullable<String>,
}

impl PersonIndividualBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(birth_date: NaiveDate) -> Self {
        Self {
            birth_date,
            gender: Nullable::Absent,
            is_pep: None,
            marital_status: Nullable::Absent,
            pep_description: Nullable::Absent,
            sex: Nullable::Absent,
            social_name: Nullable::Absent,
        }
    }

    /// Preenche `gender`.
    #[must_use]
    #[inline]
    pub fn gender(mut self, gender: impl Into<Nullable<String>>) -> Self {
        self.gender = gender.into();
        self
    }

    /// Preenche `is_pep`.
    #[must_use]
    #[inline]
    pub fn is_pep(mut self, is_pep: bool) -> Self {
        self.is_pep = Some(is_pep);
        self
    }

    /// Preenche `marital_status`.
    #[must_use]
    #[inline]
    pub fn marital_status(mut self, marital_status: impl Into<Nullable<IamMaritalStatus>>) -> Self {
        self.marital_status = marital_status.into();
        self
    }

    /// Preenche `pep_description`.
    #[must_use]
    #[inline]
    pub fn pep_description(mut self, pep_description: impl Into<Nullable<String>>) -> Self {
        self.pep_description = pep_description.into();
        self
    }

    /// Preenche `sex`.
    #[must_use]
    #[inline]
    pub fn sex(mut self, sex: impl Into<Nullable<String>>) -> Self {
        self.sex = sex.into();
        self
    }

    /// Preenche `social_name`.
    #[must_use]
    #[inline]
    pub fn social_name(mut self, social_name: impl Into<Nullable<String>>) -> Self {
        self.social_name = social_name.into();
        self
    }
}

/// ── Detalhes PF ──
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonIndividualDetailsDto {
    /// Data de nascimento (ISO 8601: YYYY-MM-DD); `null` quando não informada.
    pub birth_date: Option<NaiveDate>,
    /// Identidade de gênero (texto livre, opcional).
    pub gender: String,
    /// Pessoa Politicamente Exposta.
    pub is_pep: bool,
    /// Estado civil.
    ///
    /// Valores: `unspecified`, `single`, `married`, `divorced`, `widowed`, `stable_union`.
    pub marital_status: IamMaritalStatusOrUnspecified,
    /// Descrição do vínculo PEP, se is_pep=true.
    pub pep_description: String,
    /// Snowflake da pessoa (decimal string). Tabela-filha sem tenant_id próprio.
    pub person_id: String,
    /// Sexo biológico: "male" | "female" | "" (não informado).
    pub sex: String,
    /// Nome social (opcional).
    pub social_name: String,
}

/// Body de `PUT /v1/persons/{id}/legal-details`.
///
/// Detalha uma pessoa jurídica (razão social, tipo societário, representante).
/// Operação upsert: cria os detalhes se não existirem; atualiza se já existirem.
/// O `person_id` é extraído da URL - não deve aparecer no corpo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLegalBody {
    /// Tipo societário da empresa.
    ///
    /// Valores aceitos: `"mei"`, `"me"`, `"epp"`, `"eireli"`, `"ltda"`,
    /// `"sa"`, `"other"`. Valor desconhecido é recusado (`422`). Opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub company_type: Nullable<IamCompanyType>,
    /// Data de fundação/registro no formato ISO 8601 (`YYYY-MM-DD`). Opcional.
    /// Data que não parseia dá 422.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub founding_date: Nullable<NaiveDate>,
    /// Razão social oficial da empresa (ex.: `"Acme Comércio e Serviços Ltda"`).
    /// Campo obrigatório. Máximo 255 chars.
    pub legal_name: String,
    /// ID Snowflake (decimal string) da `Person` que atua como representante
    /// legal da empresa. Deve ser uma `Person` do tipo `"individual"` já
    /// cadastrada no mesmo tenant. Opcional. Máximo 32 chars.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub legal_representative_id: Nullable<String>,
    /// Capital social em centavos (ex.: `10000000` para R$ 100.000,00).
    /// Opcional; ausente apaga o valor gravado, como os demais campos.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub share_capital_cents: Nullable<i64>,
    /// Nome fantasia ou nome comercial (ex.: `"Acme Store"`). Opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub trade_name: Nullable<String>,
}

impl PersonLegalBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(legal_name: impl Into<String>) -> Self {
        Self {
            legal_name: legal_name.into(),
            company_type: Nullable::Absent,
            founding_date: Nullable::Absent,
            legal_representative_id: Nullable::Absent,
            share_capital_cents: Nullable::Absent,
            trade_name: Nullable::Absent,
        }
    }

    /// Preenche `company_type`.
    #[must_use]
    #[inline]
    pub fn company_type(mut self, company_type: impl Into<Nullable<IamCompanyType>>) -> Self {
        self.company_type = company_type.into();
        self
    }

    /// Preenche `founding_date`.
    #[must_use]
    #[inline]
    pub fn founding_date(mut self, founding_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.founding_date = founding_date.into();
        self
    }

    /// Preenche `legal_representative_id`.
    #[must_use]
    #[inline]
    pub fn legal_representative_id(
        mut self,
        legal_representative_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.legal_representative_id = legal_representative_id.into();
        self
    }

    /// Preenche `share_capital_cents`.
    #[must_use]
    #[inline]
    pub fn share_capital_cents(mut self, share_capital_cents: impl Into<Nullable<i64>>) -> Self {
        self.share_capital_cents = share_capital_cents.into();
        self
    }

    /// Preenche `trade_name`.
    #[must_use]
    #[inline]
    pub fn trade_name(mut self, trade_name: impl Into<Nullable<String>>) -> Self {
        self.trade_name = trade_name.into();
        self
    }
}

/// ── Detalhes PJ ──
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLegalDetailsDto {
    /// Tipo de empresa.
    ///
    /// Valores: `unspecified`, `mei`, `me`, `epp`, `eireli`, `ltda`, `sa`, `other`.
    pub company_type: IamCompanyTypeOrUnspecified,
    /// Data de fundação (ISO 8601: YYYY-MM-DD); `null` quando não informada.
    pub founding_date: Option<NaiveDate>,
    /// Razão social.
    pub legal_name: String,
    /// Snowflake do representante legal (decimal string, opcional).
    pub legal_representative_id: String,
    /// Snowflake da pessoa (decimal string). Tabela-filha sem tenant_id próprio.
    pub person_id: String,
    /// Capital social em centavos; `null` quando não informado.
    #[serde(default, with = "crate::wire::exact")]
    pub share_capital_cents: Option<i64>,
    /// Nome fantasia (opcional).
    pub trade_name: String,
}

/// Um vínculo como a tela o vê, com o nome das duas pessoas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLink {
    /// Nome da empresa no cadastro.
    pub company_name: String,
    /// A empresa (pessoa jurídica do cadastro).
    pub company_person_id: String,
    /// Quando o vínculo foi gravado.
    pub created_at: DateTime<Utc>,
    /// Só quando `role` é `custom`.
    pub custom_role_id: Option<String>,
    /// Nome do papel criado pelo tenant, só quando `role` é `custom`.
    pub custom_role_name: Option<String>,
    /// ID do vínculo.
    pub id: String,
    /// Nome do membro no cadastro.
    pub member_name: String,
    /// O membro (pessoa física ou jurídica do cadastro).
    pub member_person_id: String,
    /// `individual` ou `legal`.
    pub member_type: PersonLinkMemberType,
    /// Observação livre, ausente quando vazia.
    pub note: Option<String>,
    /// Papel do membro na empresa.
    pub role: PersonLinkRoleKind,
    /// Participação no capital em pontos-base (10000 = 100%), ausente quando não se aplica.
    pub share_basis_points: Option<i32>,
    /// Início do vínculo (`YYYY-MM-DD`), ausente quando não informado.
    pub since: Option<NaiveDate>,
    /// Fim do vínculo (`YYYY-MM-DD`), ausente enquanto vigente.
    pub until: Option<NaiveDate>,
}

/// Body de `POST /v1/persons/links`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLinkAddBody {
    /// A empresa (sempre pessoa jurídica).
    pub company_person_id: String,
    /// Obrigatório quando `role` é `custom`, e só então.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub custom_role_id: Nullable<String>,
    /// O membro (pessoa física ou jurídica).
    pub member_person_id: String,
    /// Observação livre, até 500 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Papel do membro na empresa; `custom` usa um papel criado pelo tenant.
    pub role: PersonLinkRoleKind,
    /// Participação no capital em pontos-base (10000 = 100%).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub share_basis_points: Nullable<i32>,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub since: Nullable<NaiveDate>,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub until: Nullable<NaiveDate>,
}

impl PersonLinkAddBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        company_person_id: impl Into<String>,
        member_person_id: impl Into<String>,
        role: PersonLinkRoleKind,
    ) -> Self {
        Self {
            company_person_id: company_person_id.into(),
            member_person_id: member_person_id.into(),
            role,
            custom_role_id: Nullable::Absent,
            note: Nullable::Absent,
            share_basis_points: Nullable::Absent,
            since: Nullable::Absent,
            until: Nullable::Absent,
        }
    }

    /// Preenche `custom_role_id`.
    #[must_use]
    #[inline]
    pub fn custom_role_id(mut self, custom_role_id: impl Into<Nullable<String>>) -> Self {
        self.custom_role_id = custom_role_id.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `share_basis_points`.
    #[must_use]
    #[inline]
    pub fn share_basis_points(mut self, share_basis_points: impl Into<Nullable<i32>>) -> Self {
        self.share_basis_points = share_basis_points.into();
        self
    }

    /// Preenche `since`.
    #[must_use]
    #[inline]
    pub fn since(mut self, since: impl Into<Nullable<NaiveDate>>) -> Self {
        self.since = since.into();
        self
    }

    /// Preenche `until`.
    #[must_use]
    #[inline]
    pub fn until(mut self, until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.until = until.into();
        self
    }
}

/// Vínculos em que a pessoa é a empresa ou o membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLinkList {
    /// Os vínculos, com a pessoa como empresa ou como membro.
    pub items: Vec<PersonLink>,
}

string_enum! {
    /// Tipo da pessoa do membro: só documenta os valores, o fio é texto.
    pub enum PersonLinkMemberType {
        Individual = "individual",
        Legal = "legal",
    }
}

/// Papel criado pelo tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLinkRole {
    /// Quando o papel foi criado.
    pub created_at: DateTime<Utc>,
    /// ID do papel.
    pub id: String,
    /// Vínculos ativos com o papel.
    pub in_use: i32,
    /// Nome do papel.
    pub name: String,
}

/// Body da criação e da troca de nome de um papel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLinkRoleBody {
    /// Nome do papel, de 1 a 60 caracteres, único no tenant.
    pub name: String,
}

impl PersonLinkRoleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

string_enum! {
    /// Papel do membro na empresa (só documenta os valores, o fio é texto).
    pub enum PersonLinkRoleKind {
        Partner = "partner",
        Administrator = "administrator",
        Employee = "employee",
        Contractor = "contractor",
        Contact = "contact",
        Custom = "custom",
    }
}

/// Os papéis criados pelo tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLinkRoleList {
    /// Os papéis criados pelo tenant.
    pub items: Vec<PersonLinkRole>,
}

/// Body de `PATCH /v1/persons/links/{link_id}`: troca tudo menos as pessoas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLinkUpdateBody {
    /// Obrigatório quando `role` é `custom`, e só então.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub custom_role_id: Nullable<String>,
    /// Observação livre, até 500 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Papel do membro na empresa; `custom` usa um papel criado pelo tenant.
    pub role: PersonLinkRoleKind,
    /// Participação no capital em pontos-base (10000 = 100%).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub share_basis_points: Nullable<i32>,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub since: Nullable<NaiveDate>,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub until: Nullable<NaiveDate>,
}

impl PersonLinkUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(role: PersonLinkRoleKind) -> Self {
        Self {
            role,
            custom_role_id: Nullable::Absent,
            note: Nullable::Absent,
            share_basis_points: Nullable::Absent,
            since: Nullable::Absent,
            until: Nullable::Absent,
        }
    }

    /// Preenche `custom_role_id`.
    #[must_use]
    #[inline]
    pub fn custom_role_id(mut self, custom_role_id: impl Into<Nullable<String>>) -> Self {
        self.custom_role_id = custom_role_id.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `share_basis_points`.
    #[must_use]
    #[inline]
    pub fn share_basis_points(mut self, share_basis_points: impl Into<Nullable<i32>>) -> Self {
        self.share_basis_points = share_basis_points.into();
        self
    }

    /// Preenche `since`.
    #[must_use]
    #[inline]
    pub fn since(mut self, since: impl Into<Nullable<NaiveDate>>) -> Self {
        self.since = since.into();
        self
    }

    /// Preenche `until`.
    #[must_use]
    #[inline]
    pub fn until(mut self, until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.until = until.into();
        self
    }
}

/// Body de `POST /v1/persons/lookup`.
///
/// O documento vai no corpo para não aparecer na URL: query string acaba em
/// log de acesso, de proxy e no histórico do navegador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLookupBody {
    /// CPF ou CNPJ, com ou sem máscara: o IAM compara só os dígitos.
    pub document: String,
}

impl PersonLookupBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(document: impl Into<String>) -> Self {
        Self {
            document: document.into(),
        }
    }
}

/// Body de `POST /v1/persons/{person_id}/merges`.
///
/// A pessoa do caminho é a **sobrevivente**; a do corpo é a que vira apelido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonMergeBody {
    /// Duplicata a juntar nesta pessoa (Snowflake em decimal).
    pub duplicate_person_id: String,
}

impl PersonMergeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(duplicate_person_id: impl Into<String>) -> Self {
        Self {
            duplicate_person_id: duplicate_person_id.into(),
        }
    }
}

/// Resultado da fusão de duas pessoas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonMergeDto {
    /// A duplicata, já marcada como fundida na sobrevivente.
    pub duplicate: PersonSummaryDto,
    /// Quantos apelidos que apontavam para a duplicata foram reapontados para a
    /// sobrevivente na mesma transação.
    pub flattened_aliases: i32,
    /// A pessoa que ficou.
    pub survivor: PersonSummaryDto,
}

/// Página de pessoas do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonPageDto {
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
    /// As pessoas desta página.
    pub persons: Vec<PersonSummaryDto>,
}

impl crate::Page for PersonPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PersonPageDto {
    type Item = PersonSummaryDto;
    fn into_items(self) -> Vec<PersonSummaryDto> {
        self.persons
    }
}

/// Telefones da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonPhoneListDto {
    /// Telefones da pessoa.
    pub phones: Vec<PersonPhoneRecordDto>,
}

/// ── Telefones ──
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonPhoneRecordDto {
    /// Código do país (ex.: "55" para Brasil).
    pub country_code: String,
    /// Snowflake do telefone (decimal string).
    pub id: String,
    /// Telefone principal da pessoa.
    pub is_main: bool,
    /// Número verificado por OTP.
    pub is_verified: bool,
    /// Aceita WhatsApp.
    pub is_whatsapp: bool,
    /// Número completo sem código de país (ex.: "11987654321").
    pub number: String,
    /// Snowflake da pessoa (decimal string). Tabela-filha sem tenant_id próprio.
    pub person_id: String,
    /// Tipo de telefone.
    ///
    /// Valores: `mobile`, `home`, `work`, `unspecified`.
    pub phone_type: IamPhoneTypeOrUnspecified,
}

/// Chaves Pix da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonPixKeyListDto {
    /// Chaves Pix da pessoa.
    pub pix_keys: Vec<PersonPixKeyRecordDto>,
}

/// ── Chaves Pix ──
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonPixKeyRecordDto {
    /// Snowflake da chave Pix (decimal string).
    pub id: String,
    /// Indica se esta é a chave Pix principal da pessoa.
    pub is_main: bool,
    /// Snowflake da pessoa (decimal string). Tabela-filha sem tenant_id próprio.
    pub person_id: String,
    /// Tipo da chave.
    ///
    /// Valores: `random`, `email`, `phone`, `document`, `unspecified`.
    pub pix_key_type: IamPixKeyTypeOrUnspecified,
    /// Valor da chave (e.g. email, telefone, CPF, UUID aleatório).
    pub pix_key_value: String,
}

/// Resposta (compartilhado entre GET e PUT).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonSettingsDto {
    /// `true` = recusar criar pessoa com documento já cadastrado no escopo.
    pub require_unique_document: bool,
    /// De onde veio o valor efetivo: `"organization"` ou `"tenant"` (herdado,
    /// ou default quando nenhum dos dois níveis tem linha própria).
    pub scope: IamPersonSettingsScope,
}

/// ── Messages ──────────────────────────────────────────────────────────────────
/// ── Pessoa ──
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonSummaryDto {
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Nome de exibição.
    pub display_name: String,
    /// Documento (CPF/CNPJ/estrangeiro), vazio se ausente. Até 63 caracteres.
    /// Serve à deduplicação, ao titular da conta bancária, ao RH e à nota.
    pub document: String,
    /// Snowflake da pessoa (decimal string).
    pub id: String,
    /// : quando esta duplicata foi juntada, instante RFC 3339 UTC; `null`
    /// se não foi.
    pub merged_at: Option<DateTime<Utc>>,
    /// : membro que decidiu a fusao (decimal string, vazio se ausente).
    pub merged_by_member_id: Option<String>,
    /// : vazio/nulo em quase toda pessoa. Preenchido só em quem foi
    /// juntado a outra - e é o que permite a tela dizer "este cadastro virou
    /// apelido daquele" em vez de simplesmente sumir com ele.
    pub merged_into_id: Option<String>,
    /// Snowflake da organização (decimal string, vazio se ausente).
    pub organization_id: String,
    /// Tipo de pessoa.
    ///
    /// Valores: `individual`, `legal`, `unspecified`.
    pub person_type: IamPersonTypeOrUnspecified,
    /// Etiquetas da pessoa, minúsculas. Só a listagem preenche;
    /// a ficha completa as traz em `billing_profile.tags`.
    pub tags: Vec<String>,
    /// Snowflake do tenant (decimal string).
    pub tenant_id: String,
    /// Nome fantasia da pessoa jurídica. Só a listagem preenche; nas outras
    /// leituras vem vazio (leia em `GET.../legal-details`). `display_name`
    /// continua sendo a razão social.
    pub trade_name: String,
    /// Última atualização, instante RFC 3339 UTC.
    pub updated_at: DateTime<Utc>,
}

/// Body de `PUT /v1/persons/{id}/tags`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonTagsBody {
    /// A lista inteira (substitui a anterior); `[]` limpa. Até 20 etiquetas de
    /// até 40 caracteres; caixa e espaços repetidos são normalizados.
    pub tags: Vec<String>,
}

impl PersonTagsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            tags: tags.into_iter().map(Into::into).collect(),
        }
    }
}

/// Body de `PATCH /v1/persons/{id}`.
///
/// Permite atualizar apenas o nome de exibição da pessoa. O tipo (`person_type`)
/// é imutável após a criação; mudá-lo exigiria migração de domínio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonUpdateBody {
    /// Novo nome de exibição. Mínimo 1 caractere; máximo 255.
    pub display_name: String,
    /// Novo documento. Máximo 63 caracteres. Omitido ou `null` mantém o
    /// documento gravado; texto vazio (`""`) limpa (#82).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document: Nullable<String>,
}

impl PersonUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            document: Nullable::Absent,
        }
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<Nullable<String>>) -> Self {
        self.document = document.into();
        self
    }
}

/// Body de `POST /v1/persons/{person_id}/phones`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PhoneAddBody {
    /// Código de discagem do país, sem o sinal `+` (ex.: `"55"` para Brasil,
    /// `"1"` para EUA). Máximo 5 dígitos.
    pub country_code: String,
    /// Indica se este é o telefone principal da pessoa. Se `true`, a API
    /// pode rebaixar outro telefone que estava marcado como principal.
    pub is_main: bool,
    /// Indica se o número aceita mensagens WhatsApp.
    pub is_whatsapp: bool,
    /// Número do telefone completo **sem** o código de país.
    ///
    /// Para Brasil: DDD + número (ex.: `"11987654321"`). Máximo 20 dígitos.
    pub number: String,
    /// Classificação do telefone.
    ///
    /// Valores aceitos: `"mobile"` (celular), `"home"` (residencial),
    /// `"work"` (comercial). Qualquer outro valor retorna `422`.
    pub phone_type: IamPhoneType,
}

impl PhoneAddBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        country_code: impl Into<String>,
        is_main: bool,
        is_whatsapp: bool,
        number: impl Into<String>,
        phone_type: IamPhoneType,
    ) -> Self {
        Self {
            country_code: country_code.into(),
            is_main,
            is_whatsapp,
            number: number.into(),
            phone_type,
        }
    }
}

/// Body de `PATCH /v1/phones/{phone_id}`.
///
/// Substituição completa dos campos do telefone. O `phone_id` na URL identifica
/// o registro; não é aceito no corpo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PhoneUpdateBody {
    /// Novo código de discagem do país sem o sinal `+` (ex.: `"55"`).
    pub country_code: String,
    /// Define se este passa a ser o telefone principal. Se `true`, a API
    /// pode rebaixar o anterior.
    pub is_main: bool,
    /// Atualiza a flag de aceite a WhatsApp.
    pub is_whatsapp: bool,
    /// Novo número sem código de país (ex.: `"11987654321"`).
    pub number: String,
    /// Novo tipo do telefone. Valores aceitos: `"mobile"`, `"home"`, `"work"`.
    pub phone_type: IamPhoneType,
}

impl PhoneUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        country_code: impl Into<String>,
        is_main: bool,
        is_whatsapp: bool,
        number: impl Into<String>,
        phone_type: IamPhoneType,
    ) -> Self {
        Self {
            country_code: country_code.into(),
            is_main,
            is_whatsapp,
            number: number.into(),
            phone_type,
        }
    }
}

/// Body de `POST /v1/persons/{person_id}/pix-keys`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PixKeyAddBody {
    /// Indica se esta será a chave principal da pessoa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_main: Option<bool>,
    /// `"random"`, `"email"`, `"phone"` ou `"document"`.
    pub pix_key_type: IamPixKeyType,
    /// Valor da chave (e.g. email, telefone, CPF, UUID aleatório).
    pub pix_key_value: String,
}

impl PixKeyAddBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(pix_key_type: IamPixKeyType, pix_key_value: impl Into<String>) -> Self {
        Self {
            pix_key_type,
            pix_key_value: pix_key_value.into(),
            is_main: None,
        }
    }

    /// Preenche `is_main`.
    #[must_use]
    #[inline]
    pub fn is_main(mut self, is_main: bool) -> Self {
        self.is_main = Some(is_main);
        self
    }
}

/// Uma chave publicável, como a API a mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublishableKeyDto {
    /// RFC3339: criação.
    pub created_at: DateTime<Utc>,
    /// Snowflake da chave, em decimal.
    pub id: String,
    /// O valor da chave (`pk_test_…`/`pk_live_…`). Não é segredo: vai na
    /// página do cliente.
    pub key: String,
    /// `test` ou `live`.
    pub mode: PublishableKeyModeDto,
    /// Rótulo humano.
    pub name: String,
    /// Snowflake da organização dona da chave.
    pub organization_id: String,
    /// Origens cadastradas, já normalizadas.
    pub origins: Vec<String>,
    /// Teto de requisições por minuto.
    pub requests_per_minute: i32,
    /// RFC3339: revogação, ou `null` com a chave ativa.
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Envelope da listagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublishableKeyListDto {
    /// As chaves da organização ativa, as revogadas inclusive.
    pub keys: Vec<PublishableKeyDto>,
}

string_enum! {
    /// Modo de uma chave publicável.
    pub enum PublishableKeyModeDto {
        Test = "test",
        Live = "live",
    }
}

/// Corpo do cadastro de uma origem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublishableKeyOriginBody {
    /// A origem, no formato `esquema://host[:porta]`.
    pub origin: String,
}

impl PublishableKeyOriginBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(origin: impl Into<String>) -> Self {
        Self {
            origin: origin.into(),
        }
    }
}

/// Body de `PUT /v1/iam/cache-policy`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PutCachePolicyBody {
    /// Liga ou desliga o cache offline na organização.
    pub enabled: bool,
    /// Carência offline, de 0 a 30 dias.
    pub offline_grace_days: i32,
    /// Retenção por coleção (`mail.bodies`, `chat.messages`...), em dias.
    /// O `iam` recusa coleção fora do registro, então o mapa é curto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention_days: Option<BTreeMap<String, i32>>,
}

impl PutCachePolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(enabled: bool, offline_grace_days: i32) -> Self {
        Self {
            enabled,
            offline_grace_days,
            retention_days: None,
        }
    }

    /// Preenche `retention_days`.
    #[must_use]
    #[inline]
    pub fn retention_days(mut self, retention_days: BTreeMap<String, i32>) -> Self {
        self.retention_days = Some(retention_days);
        self
    }
}

/// Body de `POST /v1/iam/app-devices`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterAppDeviceBody {
    /// Id da marca do app (`brands/<id>`).
    pub brand: String,
    /// 16 bytes aleatórios em base64url (22 caracteres), gerados pelo app.
    pub device_id: String,
    /// `android` ou `ios` (web e desktop não têm cache).
    pub platform: String,
    /// Chave pública X25519 do aparelho, base64url (43 caracteres).
    pub public_key: String,
}

impl RegisterAppDeviceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        brand: impl Into<String>,
        device_id: impl Into<String>,
        platform: impl Into<String>,
        public_key: impl Into<String>,
    ) -> Self {
        Self {
            brand: brand.into(),
            device_id: device_id.into(),
            platform: platform.into(),
            public_key: public_key.into(),
        }
    }
}

/// Resposta de `POST /v1/iam/app-devices`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterAppDeviceDto {
    /// Falso quando já estava registrado com a mesma chave.
    pub created: bool,
    /// O aparelho.
    pub device: AppDeviceDto,
}

/// Body de `POST /v1/iam/domains`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterIamDomainBody {
    /// Hostname a cadastrar, ex.: `hub.acme.com.br`.
    pub domain: String,
}

impl RegisterIamDomainBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(domain: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
        }
    }
}

/// Para onde vai a cobrança desta pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ResolvedBillingContactDto {
    /// E-mail que recebe a cobrança; `null` quando a pessoa não tem nenhum.
    pub email: Option<String>,
    /// De onde o e-mail veio; `null` com o e-mail nulo.
    pub email_source: Option<BillingContactSource>,
    /// WhatsApp que recebe a cobrança (só dígitos, com o país); `null` sem número.
    pub whatsapp: Option<String>,
    /// De onde o número veio; `null` com o número nulo.
    pub whatsapp_source: Option<BillingContactSource>,
}

/// Body de `PUT /v1/fiscal-period-policy`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetFiscalPeriodPolicyBody {
    /// Prazo máximo de manutenção pós-fechamento em dias. `0` = sem janela.
    ///
    /// O limite (`0..=366`) é **regra de negócio** e mora no domínio do `iam`
    /// (`MAX_MAINTENANCE_DAYS_LIMIT`).
    pub max_maintenance_days: i32,
    /// Escopo opcional por organização. Vazio/omitido = escopo tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
}

impl SetFiscalPeriodPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(max_maintenance_days: i32) -> Self {
        Self {
            max_maintenance_days,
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

/// Definir ou trocar o próprio PIN.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetMyCashPinBody {
    /// Senha atual da conta.
    pub current_password: Secret,
    /// Exatamente 8 dígitos, sem todos iguais nem sequência.
    pub pin: Secret,
}

impl SetMyCashPinBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(current_password: impl Into<Secret>, pin: impl Into<Secret>) -> Self {
        Self {
            current_password: current_password.into(),
            pin: pin.into(),
        }
    }
}

/// Body de `PUT /v1/persons/settings`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetSettingsBody {
    /// Escopo opcional por organização. Vazio/omitido = escopo tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// `true` = recusar criar pessoa com documento já cadastrado no escopo.
    pub require_unique_document: bool,
}

impl SetSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(require_unique_document: bool) -> Self {
        Self {
            require_unique_document,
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

/// Body de `PUT /v1/iam/sso-policy`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SsoPolicyBody {
    /// Cargo dado a quem entra pelo IdP sem conta no tenant (Snowflake, em
    /// string). Vazio desliga a criação na hora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jit_role_id: Option<String>,
    /// `true` desliga senha, passkey e login social para a equipe: só o IdP do
    /// tenant abre sessão. Quem liga vira a conta de recuperação, que segue
    /// entrando com senha.
    pub sso_only: bool,
}

impl SsoPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(sso_only: bool) -> Self {
        Self {
            sso_only,
            jit_role_id: None,
        }
    }

    /// Preenche `jit_role_id`.
    #[must_use]
    #[inline]
    pub fn jit_role_id(mut self, jit_role_id: impl Into<String>) -> Self {
        self.jit_role_id = Some(jit_role_id.into());
        self
    }
}

/// Código e PIN do supervisor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SupervisorCheckBody {
    /// Código de operador do supervisor.
    pub code: String,
    /// PIN do supervisor.
    pub pin: Secret,
}

impl SupervisorCheckBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, pin: impl Into<Secret>) -> Self {
        Self {
            code: code.into(),
            pin: pin.into(),
        }
    }
}

/// Supervisor conferido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SupervisorCheckDto {
    /// Membro do supervisor (Snowflake).
    pub supervisor_member_id: String,
}

/// Ajuste parcial. Campo ausente fica como está; `null` em `description`,
/// `logo_url`, `website_url` e `events_url` limpa. Listas vêm inteiras.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateAppClientBody {
    /// Nova descrição; `null` tira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Novo endereço de eventos; `null` tira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub events_url: Nullable<String>,
    /// Novo logo; `null` tira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub logo_url: Nullable<String>,
    /// Novo nome.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Lista nova e inteira dos escopos opcionais.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub optional_scopes: Nullable<Vec<String>>,
    /// Lista nova e inteira de endereços de volta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub redirect_uris: Nullable<Vec<String>>,
    /// Lista nova e inteira dos escopos obrigatórios.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub required_scopes: Nullable<Vec<String>>,
    /// Novo site; `null` tira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub website_url: Nullable<String>,
}

impl UpdateAppClientBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: Nullable::Absent,
            events_url: Nullable::Absent,
            logo_url: Nullable::Absent,
            name: Nullable::Absent,
            optional_scopes: Nullable::Absent,
            redirect_uris: Nullable::Absent,
            required_scopes: Nullable::Absent,
            website_url: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `events_url`.
    #[must_use]
    #[inline]
    pub fn events_url(mut self, events_url: impl Into<Nullable<String>>) -> Self {
        self.events_url = events_url.into();
        self
    }

    /// Preenche `logo_url`.
    #[must_use]
    #[inline]
    pub fn logo_url(mut self, logo_url: impl Into<Nullable<String>>) -> Self {
        self.logo_url = logo_url.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `optional_scopes`.
    #[must_use]
    #[inline]
    pub fn optional_scopes(mut self, optional_scopes: impl Into<Nullable<Vec<String>>>) -> Self {
        self.optional_scopes = optional_scopes.into();
        self
    }

    /// Preenche `redirect_uris`.
    #[must_use]
    #[inline]
    pub fn redirect_uris(mut self, redirect_uris: impl Into<Nullable<Vec<String>>>) -> Self {
        self.redirect_uris = redirect_uris.into();
        self
    }

    /// Preenche `required_scopes`.
    #[must_use]
    #[inline]
    pub fn required_scopes(mut self, required_scopes: impl Into<Nullable<Vec<String>>>) -> Self {
        self.required_scopes = required_scopes.into();
        self
    }

    /// Preenche `website_url`.
    #[must_use]
    #[inline]
    pub fn website_url(mut self, website_url: impl Into<Nullable<String>>) -> Self {
        self.website_url = website_url.into();
        self
    }
}

/// Body de alteração. Campo ausente ou vazio não mexe; `null` explícito
/// esvazia os opcionais.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateGroupBody {
    /// Cargo base novo; `null` limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub base_role_id: Nullable<String>,
    /// Descrição nova; `null` limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Só time: grupo novo; `null` solta o time.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub group_id: Nullable<String>,
    /// Nome novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Unidade nova; `null` limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit_id: Nullable<String>,
}

impl UpdateGroupBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            base_role_id: Nullable::Absent,
            description: Nullable::Absent,
            group_id: Nullable::Absent,
            name: Nullable::Absent,
            unit_id: Nullable::Absent,
        }
    }

    /// Preenche `base_role_id`.
    #[must_use]
    #[inline]
    pub fn base_role_id(mut self, base_role_id: impl Into<Nullable<String>>) -> Self {
        self.base_role_id = base_role_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `group_id`.
    #[must_use]
    #[inline]
    pub fn group_id(mut self, group_id: impl Into<Nullable<String>>) -> Self {
        self.group_id = group_id.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<Nullable<String>>) -> Self {
        self.unit_id = unit_id.into();
        self
    }
}

/// Body de `PUT /v1/iam/themes/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateIamThemeBody {
    /// Ativa o tema na mesma escrita.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activate: Option<bool>,
    /// A `version` do documento que quem grava leu. Diferente da atual: `409`.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
    /// O conteúdo novo, que substitui o anterior inteiro.
    pub theme: IamThemeContentBody,
}

impl UpdateIamThemeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64, theme: IamThemeContentBody) -> Self {
        Self {
            expected_version,
            theme,
            activate: None,
        }
    }

    /// Preenche `activate`.
    #[must_use]
    #[inline]
    pub fn activate(mut self, activate: bool) -> Self {
        self.activate = Some(activate);
        self
    }
}

/// O gestor muda o código ou destrava o PIN.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateMemberCashOperatorBody {
    /// Ausente: não muda. Vazio: tira o código. Senão 1 a 20 letras ou
    /// dígitos, único no tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<String>,
    /// Verdadeiro zera a trava do PIN.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlock: Option<bool>,
}

impl UpdateMemberCashOperatorBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            code: Nullable::Absent,
            unlock: None,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<String>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `unlock`.
    #[must_use]
    #[inline]
    pub fn unlock(mut self, unlock: bool) -> Self {
        self.unlock = Some(unlock);
        self
    }
}

/// Body de `PATCH /v1/organizations/{organization_id}`.
///
/// Atualiza campos de uma organização. O `organization_id` na URL identifica
/// o registro - não é aceito no corpo. Campos omitidos mantêm o valor atual
/// (a API interpreta string vazia como "sem alteração").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateOrganizationBody {
    /// Liga o reparent: sem isto, `parent_organization_id` é ignorado e a árvore
    /// não muda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_parent: Option<bool>,
    /// Novo email de contato. Vazio = sem alteração. Máximo 255 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_mail: Option<String>,
    /// Novo nome de exibição. Vazio = sem alteração. Máximo 255 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Novo documento fiscal (CNPJ/CPF sem formatação). Vazio = sem alteração.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// Novo tipo da organização (`headquarters`, `branch`, `franchise`,
    /// `other`). Vazio = sem alteração.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org_kind: Option<IamOrgKind>,
    /// Nova organização-mãe (reparentar). Só aplicado quando `change_parent` é
    /// `true`; nesse caso, vazio = mover para a raiz do tenant. Read-only de
    /// tenant: nunca aceito como tenant; a API valida existência e ciclos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_organization_id: Option<String>,
    /// Novo status operacional (`inactive`, `active`, `blocked`, `deleted`).
    /// Vazio = sem alteração.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<IamOrgStatus>,
}

impl UpdateOrganizationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            change_parent: None,
            contact_mail: None,
            display_name: None,
            document: None,
            org_kind: None,
            parent_organization_id: None,
            status: None,
        }
    }

    /// Preenche `change_parent`.
    #[must_use]
    #[inline]
    pub fn change_parent(mut self, change_parent: bool) -> Self {
        self.change_parent = Some(change_parent);
        self
    }

    /// Preenche `contact_mail`.
    #[must_use]
    #[inline]
    pub fn contact_mail(mut self, contact_mail: impl Into<String>) -> Self {
        self.contact_mail = Some(contact_mail.into());
        self
    }

    /// Preenche `display_name`.
    #[must_use]
    #[inline]
    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Some(display_name.into());
        self
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<String>) -> Self {
        self.document = Some(document.into());
        self
    }

    /// Preenche `org_kind`.
    #[must_use]
    #[inline]
    pub fn org_kind(mut self, org_kind: IamOrgKind) -> Self {
        self.org_kind = Some(org_kind);
        self
    }

    /// Preenche `parent_organization_id`.
    #[must_use]
    #[inline]
    pub fn parent_organization_id(mut self, parent_organization_id: impl Into<String>) -> Self {
        self.parent_organization_id = Some(parent_organization_id.into());
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: IamOrgStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// Body de `PATCH /v1/organization-units/{unit_id}`.
///
/// Atualiza nome e/ou descrição de uma unidade. O `unit_id` na URL identifica
/// o registro. Campos omitidos mantêm o valor atual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateOrganizationUnitBody {
    /// Nova descrição. Vazio = sem alteração. Máximo 2000 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Novo nome da unidade. Vazio = sem alteração. Máximo 255 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl UpdateOrganizationUnitBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: None,
            name: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// Body de `PATCH /v1/roles/{role_id}`.
///
/// Atualiza nome e/ou descrição de um role. O `role_id` na URL identifica o
/// registro. Campos omitidos mantêm o valor atual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateRoleBody {
    /// Nova descrição. Vazio = sem alteração. Máximo 2000 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Novo nome do role. Vazio = sem alteração. Máximo 100 chars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl UpdateRoleBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: None,
            name: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// Uma preferência gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UserPreferenceDto {
    /// A chave.
    pub key: String,
    /// Última gravação, RFC 3339 UTC.
    pub updated_at: DateTime<Utc>,
    /// O valor, como foi gravado.
    pub value: Value,
}

/// Corpo de `PUT /v1/me/preferences/{key}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UserPreferencePutBody {
    /// Qualquer JSON (objeto, lista, texto, número, booleano ou `null`), com
    /// no máximo 16 KiB serializado.
    pub value: Value,
}

impl UserPreferencePutBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(value: Value) -> Self {
        Self { value }
    }
}

/// Resposta de `GET /v1/me/preferences`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UserPreferencesDto {
    /// Só as chaves pedidas que existem, na ordem pedida.
    pub items: Vec<UserPreferenceDto>,
}
