//! Tipos do módulo `vision`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Corpo de anotar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAnnotationBody {
    /// O ponto do eixo.
    pub at: String,
    /// O texto (até 500 caracteres).
    pub text: String,
    /// O widget.
    pub widget_id: String,
}

impl VisionAnnotationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        at: impl Into<String>,
        text: impl Into<String>,
        widget_id: impl Into<String>,
    ) -> Self {
        Self {
            at: at.into(),
            text: text.into(),
            widget_id: widget_id.into(),
        }
    }
}

/// Uma anotação num ponto de um gráfico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAnnotationDto {
    /// O ponto do eixo (a data ou a categoria).
    pub at: String,
    /// Nome do autor.
    pub author_name: String,
    /// Autor.
    pub author_user_id: String,
    /// Criação (ISO-8601, UTC).
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// O texto.
    pub text: String,
    /// O widget.
    pub widget_id: String,
}

/// As anotações de um painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAnnotationsDto {
    /// Itens.
    pub items: Vec<VisionAnnotationDto>,
}

/// O cliente final de um link de cliente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAudienceDto {
    /// A coluna que identifica o cliente nas fontes (`cliente_id`).
    pub column: String,
    /// O nome do cliente, no topo da página pública.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// O valor dela para este cliente.
    pub value: String,
}

impl VisionAudienceDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(column: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            column: column.into(),
            value: value.into(),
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

/// Um público achado na busca.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAudienceHitDto {
    /// Id no IAM.
    pub id: String,
    /// `unit`, `group`, `team` ou `role`.
    pub kind: VisionAudienceKind,
    /// Pessoas ativas que ele alcança hoje.
    pub member_count: i32,
    /// Nome.
    pub name: String,
}

/// O resultado da busca de públicos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAudienceHitsDto {
    /// Itens, por nome.
    pub items: Vec<VisionAudienceHitDto>,
}

string_enum! {
    /// Tipo de público: só documenta os valores, o fio é texto.
    pub enum VisionAudienceKind {
        Unit = "unit",
        Group = "group",
        Team = "team",
        Role = "role",
    }
}

/// Um painel compartilhado com um público.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAudiencePanelDto {
    /// Nome.
    pub name: String,
    /// Nome do dono.
    pub owner_name: String,
    /// Painel.
    pub panel_id: String,
    /// Papel que o público recebeu: `editor` ou `viewer`.
    pub role: VisionShareRole,
    /// Widgets no painel.
    pub widget_count: i32,
}

/// Os painéis de um público.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionAudiencePanelsDto {
    /// Itens, por nome.
    pub items: Vec<VisionAudiencePanelDto>,
}

string_enum! {
    /// Tipo de uma coluna de resultado ou de fonte: só documenta os
    /// valores, o fio é texto.
    pub enum VisionColumnType {
        Text = "text",
        Int = "int",
        Decimal = "decimal",
        Date = "date",
        Timestamp = "timestamp",
        Bool = "bool",
        Enum = "enum",
    }
}

/// Corpo de salvar um painel como modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionCreateTemplateBody {
    /// Descrição (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome (1 a 80 caracteres), único na organização.
    pub name: String,
    /// O painel de origem (quem pede edita).
    pub panel_id: String,
}

impl VisionCreateTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, panel_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            panel_id: panel_id.into(),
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

/// Uma coluna de um conjunto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDatasetColumnDto {
    /// `text`, `int`, `decimal`, `date`, `timestamp` ou `bool`.
    pub column_type: VisionDatasetColumnType,
    /// Nome.
    pub name: String,
}

string_enum! {
    /// Tipo de uma coluna de conjunto do ETL: só documenta os
    /// valores, o fio é texto.
    pub enum VisionDatasetColumnType {
        Text = "text",
        Int = "int",
        Decimal = "decimal",
        Date = "date",
        Timestamp = "timestamp",
        Bool = "bool",
    }
}

/// Um conjunto publicado pelo ETL.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDatasetDto {
    /// As colunas da versão corrente.
    pub columns: Vec<VisionDatasetColumnDto>,
    /// Versão corrente.
    pub current_version: i32,
    /// Descrição.
    pub description: String,
    /// Id.
    pub id: String,
    /// `owner` ou `user`.
    pub my_role: VisionDatasetRole,
    /// Nome.
    pub name: String,
    /// Nome do dono.
    pub owner_name: String,
    /// Dono (quem publicou primeiro).
    pub owner_user_id: String,
    /// Publicação da versão corrente (ISO-8601, UTC); `null` sem versão.
    pub published_at: Option<DateTime<Utc>>,
    /// Linhas da versão corrente.
    #[serde(with = "crate::wire::exact")]
    pub row_count: i64,
    /// Tamanho da versão corrente.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Transformação que publicou.
    pub source_pipeline_id: String,
    /// Execução que publicou a versão corrente.
    pub source_run_id: String,
    /// Painéis que usam o conjunto.
    pub used_by: Vec<String>,
    /// As últimas versões (só no detalhe).
    pub versions: Vec<VisionDatasetVersionDto>,
}

string_enum! {
    /// Papel de quem pede num conjunto: só documenta os valores, o
    /// fio é texto.
    pub enum VisionDatasetRole {
        Owner = "owner",
        User = "user",
    }
}

/// Uma versão publicada de um conjunto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDatasetVersionDto {
    /// Publicação (ISO-8601, UTC).
    pub published_at: DateTime<Utc>,
    /// Linhas.
    #[serde(with = "crate::wire::exact")]
    pub row_count: i64,
    /// Tamanho.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Execução do ETL que publicou.
    pub source_run_id: String,
    /// Número.
    pub version: i32,
}

/// Os conjuntos que quem pede pode usar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDatasetsDto {
    /// Itens.
    pub items: Vec<VisionDatasetDto>,
}

/// Corpo de criar ou editar TV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDeviceBody {
    /// Nome (1 a 80 caracteres).
    pub name: String,
    /// Os painéis em rodízio (1 a 10).
    pub panel_ids: Vec<String>,
    /// Segundos em cada painel (15 a 600).
    pub rotate_seconds: i32,
}

impl VisionDeviceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        name: impl Into<String>,
        panel_ids: impl IntoIterator<Item = impl Into<String>>,
        rotate_seconds: i32,
    ) -> Self {
        Self {
            name: name.into(),
            panel_ids: panel_ids.into_iter().map(Into::into).collect(),
            rotate_seconds,
        }
    }
}

/// Uma TV pareada (ou esperando o código).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDeviceDto {
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// Último contato (ISO-8601, UTC); `null` antes do primeiro.
    pub last_seen_at: Option<DateTime<Utc>>,
    /// Nome.
    pub name: String,
    /// Pareamento (ISO-8601, UTC); `null` antes de parear.
    pub paired_at: Option<DateTime<Utc>>,
    /// Os painéis em rodízio, na ordem.
    pub panel_ids: Vec<String>,
    /// Segundos em cada painel.
    pub rotate_seconds: i32,
    /// `pairing`, `paired` ou `revoked`.
    pub status: VisionDeviceStatus,
}

/// O que a TV mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDeviceFeedDto {
    /// Id da TV.
    pub device_id: String,
    /// Nome.
    pub name: String,
    /// Os painéis, na ordem.
    pub panels: Vec<VisionPublicPanelDto>,
    /// Segundos em cada painel.
    pub rotate_seconds: i32,
}

string_enum! {
    /// Estado de uma TV: só documenta os valores, o fio é texto.
    pub enum VisionDeviceStatus {
        Pairing = "pairing",
        Paired = "paired",
        Revoked = "revoked",
    }
}

/// A TV criada, com o código de pareamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDeviceWithCodeDto {
    /// A TV.
    pub device: VisionDeviceDto,
    /// Código de 8 caracteres, mostrado uma vez: digite na TV.
    pub pairing_code: String,
    /// Até quando o código vale (ISO-8601, UTC).
    pub pairing_expires_at: Option<DateTime<Utc>>,
}

/// As TVs de quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDevicesDto {
    /// Itens.
    pub items: Vec<VisionDeviceDto>,
}

/// Corpo do detalhe de um ponto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDrillBody {
    /// A coluna do ponto clicado (a agrupada, ou `bucket` na série no tempo).
    pub column: String,
    /// Os filtros em uso.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub filters: Nullable<Map<String, Value>>,
    /// Vazio: as linhas por trás do ponto. Uma coluna de `drill_columns`: o
    /// mesmo número agrupado por ela, só do ponto clicado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_column: Option<String>,
    /// O valor clicado, como veio na linha.
    pub value: Map<String, Value>,
}

impl VisionDrillBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(column: impl Into<String>, value: Map<String, Value>) -> Self {
        Self {
            column: column.into(),
            value,
            filters: Nullable::Absent,
            next_column: None,
        }
    }

    /// Preenche `filters`.
    #[must_use]
    #[inline]
    pub fn filters(mut self, filters: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.filters = filters.into();
        self
    }

    /// Preenche `next_column`.
    #[must_use]
    #[inline]
    pub fn next_column(mut self, next_column: impl Into<String>) -> Self {
        self.next_column = Some(next_column.into());
        self
    }
}

/// Corpo de duplicar painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDuplicateBody {
    /// Nome da cópia.
    pub name: String,
}

impl VisionDuplicateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// O painel duplicado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionDuplicateDto {
    /// A cópia, de quem pediu.
    pub panel: VisionPanelDto,
    /// Widgets que ficaram de fora (fonte que quem pediu não lê).
    pub skipped_widgets: Vec<String>,
}

/// Corpo com os filtros em uso na tela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct VisionFiltersBody {
    /// Os valores escolhidos na barra de filtros. Ausente = os padrões.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub filters: Nullable<Map<String, Value>>,
}

impl VisionFiltersBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            filters: Nullable::Absent,
        }
    }

    /// Preenche `filters`.
    #[must_use]
    #[inline]
    pub fn filters(mut self, filters: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.filters = filters.into();
        self
    }
}

/// Corpo de criar painel a partir de modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct VisionFromTemplateBody {
    /// Nome do painel novo; vazio usa o nome do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl VisionFromTemplateBody {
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

string_enum! {
    /// Evento do histórico do painel: só documenta os valores, o fio
    /// é texto.
    pub enum VisionHistoryAction {
        Created = "created",
        Updated = "updated",
        LayoutSaved = "layout_saved",
        MemberSet = "member_set",
        MemberRemoved = "member_removed",
        Transferred = "transferred",
        LinkCreated = "link_created",
        LinkRevoked = "link_revoked",
        Duplicated = "duplicated",
        AudienceSet = "audience_set",
        AudienceRemoved = "audience_removed",
        Restored = "restored",
    }
}

/// Um evento do histórico do painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionHistoryEntryDto {
    /// `created`, `updated`, `layout_saved`, `member_set`, `member_removed`,
    /// `transferred`, `link_created`, `link_revoked`, `duplicated`,
    /// `audience_set`, `audience_removed` ou `restored`.
    pub action: VisionHistoryAction,
    /// Nome de quem fez.
    pub actor_name: String,
    /// Quem fez.
    pub actor_user_id: String,
    /// Quando (ISO-8601, UTC).
    pub at: DateTime<Utc>,
    /// O detalhe.
    pub detail: Map<String, Value>,
    /// Id.
    pub id: String,
}

/// Página do histórico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionHistoryPageDto {
    /// Do mais recente para o mais antigo.
    pub items: Vec<VisionHistoryEntryDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for VisionHistoryPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for VisionHistoryPageDto {
    type Item = VisionHistoryEntryDto;
    fn into_items(self) -> Vec<VisionHistoryEntryDto> {
        self.items
    }
}

/// Corpo da gravação da grade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionLayoutBody {
    /// A versão lida. Outra pessoa editou antes: `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// A grade inteira: widget fora da lista é removido.
    pub widgets: Vec<VisionLayoutWidgetBody>,
}

impl VisionLayoutBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        version: i64,
        widgets: impl IntoIterator<Item = impl Into<VisionLayoutWidgetBody>>,
    ) -> Self {
        Self {
            version,
            widgets: widgets.into_iter().map(Into::into).collect(),
        }
    }
}

/// Um widget na gravação da grade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionLayoutWidgetBody {
    /// Altura (1 a 24).
    pub h: i32,
    /// Vazio = widget novo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// O tipo de gráfico.
    pub kind: VisionWidgetKind,
    /// Formatação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub options: Nullable<Map<String, Value>>,
    /// Frequência própria (mesmo menu do painel); `0` ou ausente segue o
    /// painel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_every_minutes: Option<i32>,
    /// A fonte.
    pub source: Map<String, Value>,
    /// Título.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Largura (1 a 12).
    pub w: i32,
    /// Coluna (0 a 11).
    pub x: i32,
    /// Linha.
    pub y: i32,
}

impl VisionLayoutWidgetBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: VisionLayoutWidgetBodyRequired) -> Self {
        Self {
            h: required.h,
            kind: required.kind,
            source: required.source,
            w: required.w,
            x: required.x,
            y: required.y,
            id: None,
            options: Nullable::Absent,
            refresh_every_minutes: None,
            title: None,
        }
    }

    /// Preenche `id`.
    #[must_use]
    #[inline]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Preenche `options`.
    #[must_use]
    #[inline]
    pub fn options(mut self, options: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.options = options.into();
        self
    }

    /// Preenche `refresh_every_minutes`.
    #[must_use]
    #[inline]
    pub fn refresh_every_minutes(mut self, refresh_every_minutes: i32) -> Self {
        self.refresh_every_minutes = Some(refresh_every_minutes);
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// Campos obrigatórios de [`VisionLayoutWidgetBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct VisionLayoutWidgetBodyRequired {
    /// Altura (1 a 24).
    pub h: i32,
    /// O tipo de gráfico.
    pub kind: VisionWidgetKind,
    /// A fonte.
    pub source: Map<String, Value>,
    /// Largura (1 a 12).
    pub w: i32,
    /// Coluna (0 a 11).
    pub x: i32,
    /// Linha.
    pub y: i32,
}

/// Corpo de criar link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionLinkBody {
    /// Link de cliente: o recorte forçado em todo widget. Recusado (`412
    /// audience_column_missing`) quando algum widget com dado não filtra pela
    /// coluna.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub audience: Nullable<VisionAudienceDto>,
    /// Origens que podem incorporar (até 5, `https://...`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embed_origins: Option<Vec<String>>,
    /// Dias até vencer (1 a 365).
    pub expires_in_days: i32,
    /// Rótulo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Filtros travados.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locked_filters: Nullable<Map<String, Value>>,
    /// Senha opcional (8 a 128 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<Secret>,
}

impl VisionLinkBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expires_in_days: i32) -> Self {
        Self {
            expires_in_days,
            audience: Nullable::Absent,
            embed_origins: None,
            label: None,
            locked_filters: Nullable::Absent,
            password: None,
        }
    }

    /// Preenche `audience`.
    #[must_use]
    #[inline]
    pub fn audience(mut self, audience: impl Into<Nullable<VisionAudienceDto>>) -> Self {
        self.audience = audience.into();
        self
    }

    /// Preenche `embed_origins`.
    #[must_use]
    #[inline]
    pub fn embed_origins(
        mut self,
        embed_origins: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.embed_origins = Some(embed_origins.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `label`.
    #[must_use]
    #[inline]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Preenche `locked_filters`.
    #[must_use]
    #[inline]
    pub fn locked_filters(
        mut self,
        locked_filters: impl Into<Nullable<Map<String, Value>>>,
    ) -> Self {
        self.locked_filters = locked_filters.into();
        self
    }

    /// Preenche `password`.
    #[must_use]
    #[inline]
    pub fn password(mut self, password: impl Into<Secret>) -> Self {
        self.password = Some(password.into());
        self
    }
}

/// Um link público.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionLinkDto {
    /// O recorte do link de cliente: `{column, value, name}`, ou `null` no
    /// link comum.
    pub audience: Option<VisionAudienceDto>,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Origens que podem incorporar o painel em `iframe`.
    pub embed_origins: Vec<String>,
    /// Vencimento (ISO-8601, UTC).
    pub expires_at: DateTime<Utc>,
    /// Pede senha.
    pub has_password: bool,
    /// Id.
    pub id: String,
    /// Rótulo.
    pub label: String,
    /// Último uso (ISO-8601, UTC); `null` se nunca usado.
    pub last_used_at: Option<DateTime<Utc>>,
    /// Os filtros travados: o recorte que quem abre vê.
    pub locked_filters: Map<String, Value>,
    /// O painel.
    pub panel_id: String,
    /// `active`, `expired` ou `revoked`.
    pub status: VisionLinkStatus,
}

string_enum! {
    /// Estado de um link público: só documenta os valores, o fio é
    /// texto.
    pub enum VisionLinkStatus {
        Active = "active",
        Expired = "expired",
        Revoked = "revoked",
    }
}

/// O link criado, com o token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionLinkWithTokenDto {
    /// O link.
    pub link: VisionLinkDto,
    /// O token, mostrado uma vez: vai no endereço público.
    pub token: Secret,
}

/// Os links de um painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionLinksDto {
    /// Itens.
    pub items: Vec<VisionLinkDto>,
}

/// Uma pessoa com papel no painel ou acesso ao conjunto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionMemberDto {
    /// Quando entrou (ISO-8601, UTC).
    pub added_at: DateTime<Utc>,
    /// Vínculo na organização.
    pub member_id: String,
    /// Nome.
    pub name: String,
    /// `owner`, `editor` ou `viewer` no painel; vazio na lista de quem acessa
    /// um conjunto (ali o acesso não tem papel).
    pub role: VisionMemberRole,
    /// Usuário.
    pub user_id: String,
}

string_enum! {
    /// Papel de quem acessa: o do painel, ou vazio na lista de um
    /// conjunto. Só documenta os valores, o fio é texto.
    pub enum VisionMemberRole {
        Owner = "owner",
        Editor = "editor",
        Viewer = "viewer",
        Empty = "",
    }
}

/// As pessoas de um painel ou conjunto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionMembersDto {
    /// Itens, o dono primeiro.
    pub items: Vec<VisionMemberDto>,
}

/// Corpo da abertura do link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct VisionOpenLinkBody {
    /// A senha, quando o link pede.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<Secret>,
}

impl VisionOpenLinkBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { password: None }
    }

    /// Preenche `password`.
    #[must_use]
    #[inline]
    pub fn password(mut self, password: impl Into<Secret>) -> Self {
        self.password = Some(password.into());
        self
    }
}

/// Uma coluna do resultado de um widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionOutputColumnDto {
    /// `text`, `int`, `decimal`, `date`, `timestamp`, `bool` ou `enum` (a
    /// coluna `bucket` da série no tempo sai `date`).
    pub column_type: VisionColumnType,
    /// Chave em cada linha de `rows`.
    pub key: String,
    /// Rótulo.
    pub label: String,
    /// `true` quando a coluna é número (o eixo do valor).
    pub numeric: bool,
}

/// Corpo do pareamento da TV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPairBody {
    /// O código mostrado na tela de TVs.
    pub code: String,
}

impl VisionPairBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

/// A TV pareada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPairDto {
    /// Id da TV.
    pub device_id: String,
    /// Token da TV: guarde e mande em `X-Vision-Device`.
    pub device_token: Secret,
    /// Nome.
    pub name: String,
}

/// Um público com quem o painel está compartilhado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPanelAudienceDto {
    /// Quando (ISO-8601, UTC).
    pub added_at: DateTime<Utc>,
    /// Id no IAM.
    pub id: String,
    /// `unit` (área), `group`, `team` ou `role` (cargo).
    pub kind: VisionAudienceKind,
    /// Nome no IAM quando foi compartilhado.
    pub name: String,
    /// `editor` ou `viewer`.
    pub role: VisionShareRole,
}

/// Os públicos de um painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPanelAudiencesDto {
    /// Itens, na ordem em que entraram.
    pub items: Vec<VisionPanelAudienceDto>,
}

/// Os dados de um painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPanelDataDto {
    /// Os filtros em uso (os pedidos ou os padrões).
    pub filters: Map<String, Value>,
    /// Última atualização do painel (ISO-8601, UTC); `null` se nunca.
    pub last_refreshed_at: Option<DateTime<Utc>>,
    /// Um por widget.
    pub widgets: Vec<VisionWidgetDataDto>,
}

/// Um painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPanelDto {
    /// Criação (ISO-8601, UTC).
    pub created_at: DateTime<Utc>,
    /// Descrição.
    pub description: String,
    /// Favorito de quem pede.
    pub favorite: bool,
    /// Os filtros do painel (campos e valores padrão).
    pub filters: Map<String, Value>,
    /// Página inicial de quem pede na organização.
    pub home: bool,
    /// Id (snowflake como string).
    pub id: String,
    /// Última atualização (ISO-8601, UTC), `null` se nunca.
    pub last_refreshed_at: Option<DateTime<Utc>>,
    /// Pessoas com papel no painel.
    pub member_count: i32,
    /// O papel de quem pede: `owner`, `editor` ou `viewer` (o painel público
    /// sai `viewer`).
    pub my_role: VisionPanelRole,
    /// Nome.
    pub name: String,
    /// Próxima atualização da agenda (ISO-8601, UTC), `null` sem agenda.
    pub next_refresh_at: Option<DateTime<Utc>>,
    /// Organização do painel.
    pub organization_id: String,
    /// Nome do dono.
    pub owner_name: String,
    /// Dono.
    pub owner_user_id: String,
    /// Horário fixo da diária, em minutos depois da meia-noite de Brasília;
    /// ausente sem horário fixo.
    pub refresh_at_minute: Option<i32>,
    /// Dias da semana da agenda: máscara, segunda no bit 0 e domingo no bit
    /// 6 (127 = todos, 31 = dias úteis).
    pub refresh_days: i32,
    /// Atualização automática em minutos: `0` (sem agenda), 15, 30, 60, 180,
    /// 360, 720 ou 1440.
    pub refresh_every_minutes: i32,
    /// Aparência do painel: `category_colors` com a cor fixa de
    /// cada categoria. `{}` sem escolha.
    pub style: Map<String, Value>,
    /// O tema que pinta o painel: o escolhido em `style.theme_id`,
    /// senão o padrão da organização. `null` sem tema (aparência do site) e
    /// na listagem. Campos como em `VisionThemeDto`, sem datas e versão.
    pub theme: Option<Map<String, Value>>,
    /// Última edição (ISO-8601, UTC).
    pub updated_at: DateTime<Utc>,
    /// Versão; sobe a cada edição. Mande a lida ao editar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Widgets na grade.
    pub widget_count: i32,
    /// A grade. Vazia na listagem.
    pub widgets: Vec<VisionWidgetDto>,
}

/// Página de painéis (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPanelPageDto {
    /// Itens, do mais recente para o mais antigo.
    pub items: Vec<VisionPanelDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for VisionPanelPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for VisionPanelPageDto {
    type Item = VisionPanelDto;
    fn into_items(self) -> Vec<VisionPanelDto> {
        self.items
    }
}

string_enum! {
    /// Papel de quem pede no painel: só documenta os valores, o fio
    /// é texto.
    pub enum VisionPanelRole {
        Owner = "owner",
        Editor = "editor",
        Viewer = "viewer",
    }
}

/// Favorito e página inicial de quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPreferencesBody {
    /// Favorito.
    pub favorite: bool,
    /// Página inicial na organização (tira a marca do anterior).
    pub home: bool,
}

impl VisionPreferencesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(favorite: bool, home: bool) -> Self {
        Self { favorite, home }
    }
}

/// Corpo da prévia do construtor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPreviewBody {
    /// Os filtros do painel em uso.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub filters: Nullable<Map<String, Value>>,
    /// A fonte, como vai no widget.
    pub source: Map<String, Value>,
}

impl VisionPreviewBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(source: Map<String, Value>) -> Self {
        Self {
            source,
            filters: Nullable::Absent,
        }
    }

    /// Preenche `filters`.
    #[must_use]
    #[inline]
    pub fn filters(mut self, filters: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.filters = filters.into();
        self
    }
}

/// Um painel aberto por fora (TV ou link).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionPublicPanelDto {
    /// O cliente final do link de cliente; vazio nos demais.
    pub audience_name: String,
    /// Nome da organização, para o rodapé.
    pub brand_name: String,
    /// Os dados.
    pub data: VisionPanelDataDto,
    /// Origens que podem incorporar (link).
    pub embed_origins: Vec<String>,
    /// O painel, sem a fonte dos widgets.
    pub panel: VisionPanelDto,
}

/// Quantos widgets foram pedidos de novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionRefreshDto {
    /// Widgets pedidos ao `reports`.
    pub requested: i32,
}

/// Corpo de voltar a uma versão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionRestoreBody {
    /// A versão do painel que quem pede leu (não a versão a que voltar, que
    /// vai no caminho). Outra pessoa editou antes: `409`.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
}

impl VisionRestoreBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64) -> Self {
        Self { expected_version }
    }
}

/// Corpo de criar ou editar painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSavePanelBody {
    /// Descrição (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Os filtros do painel. Ausente = nenhum.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub filters: Nullable<Map<String, Value>>,
    /// Nome (1 a 120 caracteres).
    pub name: String,
    /// Horário fixo da diária (0 a 1439 minutos depois da meia-noite de
    /// Brasília). Só com `refresh_every_minutes = 1440`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub refresh_at_minute: Nullable<i32>,
    /// Dias da semana da agenda (máscara, segunda no bit 0). Ausente ou `0`
    /// = todos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_days: Option<i32>,
    /// `0` (sem agenda), 15, 30, 60, 180, 360, 720 ou 1440.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_every_minutes: Option<i32>,
    /// Aparência do painel: `{"category_colors": {"Cancelado":
    /// "danger"}}`, cor só por token. Ausente na edição mantém a atual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub style: Nullable<Map<String, Value>>,
    /// A versão lida. Obrigatória na edição (ausente é `422`);
    /// ignorada na criação. Outra pessoa editou antes: `409`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub version: Nullable<i64>,
}

impl VisionSavePanelBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            filters: Nullable::Absent,
            refresh_at_minute: Nullable::Absent,
            refresh_days: None,
            refresh_every_minutes: None,
            style: Nullable::Absent,
            version: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `filters`.
    #[must_use]
    #[inline]
    pub fn filters(mut self, filters: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.filters = filters.into();
        self
    }

    /// Preenche `refresh_at_minute`.
    #[must_use]
    #[inline]
    pub fn refresh_at_minute(mut self, refresh_at_minute: impl Into<Nullable<i32>>) -> Self {
        self.refresh_at_minute = refresh_at_minute.into();
        self
    }

    /// Preenche `refresh_days`.
    #[must_use]
    #[inline]
    pub fn refresh_days(mut self, refresh_days: i32) -> Self {
        self.refresh_days = Some(refresh_days);
        self
    }

    /// Preenche `refresh_every_minutes`.
    #[must_use]
    #[inline]
    pub fn refresh_every_minutes(mut self, refresh_every_minutes: i32) -> Self {
        self.refresh_every_minutes = Some(refresh_every_minutes);
        self
    }

    /// Preenche `style`.
    #[must_use]
    #[inline]
    pub fn style(mut self, style: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.style = style.into();
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: impl Into<Nullable<i64>>) -> Self {
        self.version = version.into();
        self
    }
}

/// Corpo de criar ou editar tema. Cor só `#rrggbb`; o contraste do texto
/// sobre o fundo abaixo de 4,5:1 (e do texto apagado abaixo de 3:1) é `422`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSaveThemeBody {
    /// Marca.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub brand: Nullable<Map<String, Value>>,
    /// Rodapé.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub footer: Nullable<Map<String, Value>>,
    /// Cabeçalho.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub header: Nullable<Map<String, Value>>,
    /// Travar as cores do construtor nas do tema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    /// Nome (1 a 80 caracteres), único na organização.
    pub name: String,
    /// Cores e tipografia (ver `VisionThemeDto.tokens`). Ausente = nenhuma.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub tokens: Nullable<Map<String, Value>>,
    /// A versão lida. Obrigatória na edição; ignorada na criação. Outra
    /// pessoa editou antes: `409`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub version: Nullable<i64>,
    /// Marca d'água.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub watermark: Nullable<Map<String, Value>>,
}

impl VisionSaveThemeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            brand: Nullable::Absent,
            footer: Nullable::Absent,
            header: Nullable::Absent,
            locked: None,
            tokens: Nullable::Absent,
            version: Nullable::Absent,
            watermark: Nullable::Absent,
        }
    }

    /// Preenche `brand`.
    #[must_use]
    #[inline]
    pub fn brand(mut self, brand: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.brand = brand.into();
        self
    }

    /// Preenche `footer`.
    #[must_use]
    #[inline]
    pub fn footer(mut self, footer: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.footer = footer.into();
        self
    }

    /// Preenche `header`.
    #[must_use]
    #[inline]
    pub fn header(mut self, header: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.header = header.into();
        self
    }

    /// Preenche `locked`.
    #[must_use]
    #[inline]
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = Some(locked);
        self
    }

    /// Preenche `tokens`.
    #[must_use]
    #[inline]
    pub fn tokens(mut self, tokens: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.tokens = tokens.into();
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: impl Into<Nullable<i64>>) -> Self {
        self.version = version.into();
        self
    }

    /// Preenche `watermark`.
    #[must_use]
    #[inline]
    pub fn watermark(mut self, watermark: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.watermark = watermark.into();
        self
    }
}

/// Corpo de compartilhar com um público.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSetAudienceBody {
    /// Id no IAM (de `GET /v1/vision/audiences`).
    pub id: String,
    /// `unit` (área, com as de baixo), `group` (com os times dele), `team`
    /// ou `role` (cargo).
    pub kind: VisionAudienceKind,
    /// `editor` ou `viewer`.
    pub role: VisionShareRole,
}

impl VisionSetAudienceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(id: impl Into<String>, kind: VisionAudienceKind, role: VisionShareRole) -> Self {
        Self {
            id: id.into(),
            kind,
            role,
        }
    }
}

/// Corpo de dar acesso ao conjunto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSetDatasetMemberBody {
    /// Vínculo da pessoa na organização.
    pub member_id: String,
}

impl VisionSetDatasetMemberBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>) -> Self {
        Self {
            member_id: member_id.into(),
        }
    }
}

/// Corpo de dar papel a alguém.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSetMemberBody {
    /// Vínculo da pessoa na organização (de `/v1/members`).
    pub member_id: String,
    /// `editor` ou `viewer`.
    pub role: VisionShareRole,
}

impl VisionSetMemberBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>, role: VisionShareRole) -> Self {
        Self {
            member_id: member_id.into(),
            role,
        }
    }
}

string_enum! {
    /// Papel dado a uma pessoa ou a um público: só documenta os
    /// valores, o fio é texto.
    pub enum VisionShareRole {
        Editor = "editor",
        Viewer = "viewer",
    }
}

/// Uma coluna de uma fonte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSourceColumnDto {
    /// Agregações aceitas.
    pub aggregations: Vec<String>,
    /// Tipo: `text`, `int`, `decimal`, `date`, `timestamp`, `bool` ou `enum`.
    pub column_type: VisionColumnType,
    /// Valores possíveis, quando é lista fechada.
    pub enum_values: Vec<String>,
    /// Pode filtrar.
    pub filterable: bool,
    /// Pode agrupar.
    pub groupable: bool,
    /// Nome.
    pub name: String,
    /// Pode listar.
    pub selectable: bool,
    /// Pode ordenar.
    pub sortable: bool,
}

/// Uma fonte para widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSourceDto {
    /// As colunas.
    pub columns: Vec<VisionSourceColumnDto>,
    /// Descrição.
    pub description: String,
    /// `query` (dataset do sistema) ou `dataset` (conjunto do ETL).
    pub kind: VisionSourceKind,
    /// Nome de vitrine.
    pub name: String,
    /// Nome do dataset do sistema ou id do conjunto.
    pub r#ref: String,
    /// Última publicação (conjunto, ISO-8601, UTC), `null` no dataset do sistema.
    pub updated_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Tipo de fonte de widget: só documenta os valores, o fio é
    /// texto.
    pub enum VisionSourceKind {
        Query = "query",
        Dataset = "dataset",
    }
}

string_enum! {
    /// Estado da fonte de um widget: só documenta os valores, o fio
    /// é texto.
    pub enum VisionSourceState {
        Ok = "ok",
        Orphaned = "orphaned",
    }
}

/// As fontes que quem pede pode usar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionSourcesDto {
    /// Itens.
    pub items: Vec<VisionSourceDto>,
}

/// Um modelo de painel da organização: a definição de um painel,
/// sem o dado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionTemplateDto {
    /// A definição guardada: `name`, `description`, `refresh`,
    /// `filters`, `style` e `widgets` (cada um com `kind`, `title`,
    /// `x`, `y`, `w`, `h`, `source` e `options`, sem id).
    pub body: Map<String, Value>,
    /// Criação (ISO-8601, UTC).
    pub created_at: DateTime<Utc>,
    /// Quem salvou (id do usuário).
    pub created_by: String,
    /// Nome de quem salvou.
    pub created_by_name: String,
    /// Descrição.
    pub description: String,
    /// Id (snowflake como string).
    pub id: String,
    /// Quem pede foi quem salvou: só essa pessoa troca o nome e apaga.
    pub mine: bool,
    /// Nome (único na organização).
    pub name: String,
    /// Organização dona.
    pub organization_id: String,
    /// Publicado para a organização; senão só quem salvou vê.
    pub shared: bool,
    /// Última alteração (ISO-8601, UTC).
    pub updated_at: DateTime<Utc>,
    /// Versão; sobe a cada troca de nome ou descrição.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Quantos widgets a grade tem.
    pub widget_count: i32,
}

/// Os modelos que quem pede vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionTemplatesDto {
    /// Itens.
    pub items: Vec<VisionTemplateDto>,
}

/// Um tema da organização: a identidade visual dos painéis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionThemeDto {
    /// Marca: `name`.
    pub brand: Map<String, Value>,
    /// Criação (ISO-8601, UTC).
    pub created_at: DateTime<Utc>,
    /// Rodapé: `text` e `page_number`.
    pub footer: Map<String, Value>,
    /// Cabeçalho: `enabled`, `show_period`, `show_updated`.
    pub header: Map<String, Value>,
    /// Id (snowflake como string).
    pub id: String,
    /// O padrão da organização (vale para painel sem tema escolhido).
    pub is_default: bool,
    /// Quem edita o painel só escolhe entre as cores do tema.
    pub locked: bool,
    /// Nome (único na organização).
    pub name: String,
    /// Organização dona.
    pub organization_id: String,
    /// Cores e tipografia: `light` e `dark` com `palette` (até 8
    /// `#rrggbb`) e `accent`, `bg`, `surface`, `fg`, `muted`,
    /// `success`, `warning`, `danger`; `font` (`site`, `sans`,
    /// `serif`, `mono`), `scale` (`s`, `m`, `l`), `frame`
    /// (`card`, `plain`, `none`), `decimals` (0 a 4) e `prefix`.
    pub tokens: Map<String, Value>,
    /// Última edição (ISO-8601, UTC).
    pub updated_at: DateTime<Utc>,
    /// Versão; sobe a cada edição. Mande a lida ao editar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Marca d'água: `text`, `opacity` (5 a 30), `position`
    /// (`center`, `corner`) e `where` (`screen`, `tv`, `link`,
    /// `print`). `{}` sem marca d'água.
    pub watermark: Map<String, Value>,
}

/// Os temas da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionThemesDto {
    /// Itens, o padrão primeiro.
    pub items: Vec<VisionThemeDto>,
}

/// Corpo de passar o painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionTransferBody {
    /// Usuário que passa a ser o dono (precisa ter papel no painel).
    pub user_id: String,
}

impl VisionTransferBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

/// Corpo de trocar nome e descrição de um modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionUpdateTemplateBody {
    /// Descrição (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome (1 a 80 caracteres), único na organização.
    pub name: String,
    /// A versão lida. Mudou no meio: `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl VisionUpdateTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, version: i64) -> Self {
        Self {
            name: name.into(),
            version,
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

string_enum! {
    /// O que gerou uma versão guardada do painel: só documenta os
    /// valores, o fio é texto.
    pub enum VisionVersionAction {
        Created = "created",
        Updated = "updated",
        LayoutSaved = "layout_saved",
        Restored = "restored",
        Baseline = "baseline",
    }
}

/// Uma versão guardada do painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionVersionDto {
    /// `created`, `updated`, `layout_saved`, `restored` ou `baseline`.
    pub action: VisionVersionAction,
    /// A definição inteira (nome, agenda, filtros e grade).
    pub definition: Map<String, Value>,
    /// Nome do painel nessa versão.
    pub name: String,
    /// Horário fixo da versão.
    pub refresh_at_minute: Option<i32>,
    /// Dias da agenda da versão.
    pub refresh_days: i32,
    /// Agenda da versão.
    pub refresh_every_minutes: i32,
    /// Quando (ISO-8601, UTC).
    pub saved_at: DateTime<Utc>,
    /// Quem salvou.
    pub saved_by_name: String,
    /// A versão do painel depois da gravação.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Títulos dos widgets, na ordem da grade.
    pub widget_titles: Vec<String>,
}

/// Página de versões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionVersionPageDto {
    /// Da mais recente para a mais antiga.
    pub items: Vec<VisionVersionDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for VisionVersionPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for VisionVersionPageDto {
    type Item = VisionVersionDto;
    fn into_items(self) -> Vec<VisionVersionDto> {
        self.items
    }
}

/// Os dados de um widget, lidos da fotografia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionWidgetDataDto {
    /// As colunas das linhas.
    pub columns: Vec<VisionOutputColumnDto>,
    /// Quando a fotografia de comparação foi tirada (ISO-8601, UTC); `null`
    /// sem comparação.
    pub compare_generated_at: Option<DateTime<Utc>>,
    /// As linhas do período de comparação, quando o widget compara.
    pub compare_rows: Option<Vec<Map<String, Value>>>,
    /// Até quando o dado está atualizado na réplica.
    pub data_as_of: String,
    /// Frase do último erro, quando houve.
    pub error: String,
    /// Quando a fotografia foi tirada (ISO-8601, UTC); `null` sem fotografia.
    pub generated_at: Option<DateTime<Utc>>,
    /// `true` quando há pedido em andamento além do que foi mostrado.
    pub refreshing: bool,
    /// Linhas devolvidas.
    #[serde(with = "crate::wire::exact")]
    pub row_count: i64,
    /// As linhas (objetos, chave = `columns[].key`).
    pub rows: Vec<Map<String, Value>>,
    /// `pending` (pedido, sem resultado ainda), `fresh`, `stale` (o último
    /// pedido falhou; as linhas são da fotografia anterior), `failed`,
    /// `orphaned` (autor sem acesso), `empty` (texto) ou `restricted` (link de
    /// cliente e a fonte sem a coluna do cliente: o widget não mostra nada).
    pub status: VisionWidgetDataStatus,
    /// `true` quando o resultado foi cortado no teto de pontos.
    pub truncated: bool,
    /// O widget.
    pub widget_id: String,
}

string_enum! {
    /// Estado dos dados de um widget: só documenta os valores, o fio
    /// é texto.
    pub enum VisionWidgetDataStatus {
        Pending = "pending",
        Fresh = "fresh",
        Stale = "stale",
        Failed = "failed",
        Orphaned = "orphaned",
        Empty = "empty",
        Restricted = "restricted",
    }
}

/// Um widget da grade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VisionWidgetDto {
    /// As colunas oferecidas no "Detalhar por" (vazio: o widget não detalha).
    pub drill_columns: Vec<String>,
    /// Altura em linhas.
    pub h: i32,
    /// Id (snowflake como string).
    pub id: String,
    /// `kpi`, `bar`, `line`, `area`, `pie`, `donut`, `table`, `text`, `funnel`,
    /// `uf_map`, `heatmap`, `combo`, `gauge`, `pivot`, `scatter`, `treemap` ou
    /// `waterfall`.
    pub kind: VisionWidgetKind,
    /// Formatação e dicas de desenho.
    pub options: Map<String, Value>,
    /// As colunas do resultado.
    pub outputs: Vec<VisionOutputColumnDto>,
    /// Frequência própria em minutos; `0` segue a agenda do painel.
    pub refresh_every_minutes: i32,
    /// A fonte: `{"kind":"query"...}`, `{"kind":"dataset"...}` ou
    /// `{"kind":"none"}`.
    pub source: Map<String, Value>,
    /// Nome de quem publicou a fonte.
    pub source_author_name: String,
    /// Quem publicou a fonte: a consulta roda com o acesso dessa pessoa.
    pub source_author_user_id: String,
    /// `ok` ou `orphaned` (o autor perdeu o acesso: o widget congela).
    pub source_state: VisionSourceState,
    /// Título.
    pub title: String,
    /// Largura em colunas.
    pub w: i32,
    /// Coluna na grade de 12.
    pub x: i32,
    /// Linha na grade.
    pub y: i32,
}

string_enum! {
    /// Tipo de gráfico de um widget: só documenta os valores, o fio
    /// é texto.
    pub enum VisionWidgetKind {
        Kpi = "kpi",
        Bar = "bar",
        Line = "line",
        Area = "area",
        Pie = "pie",
        Donut = "donut",
        Table = "table",
        Text = "text",
        Funnel = "funnel",
        UfMap = "uf_map",
        Heatmap = "heatmap",
        Combo = "combo",
        Gauge = "gauge",
        Pivot = "pivot",
        Scatter = "scatter",
        Treemap = "treemap",
        Waterfall = "waterfall",
    }
}
