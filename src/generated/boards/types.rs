//! Tipos do módulo `boards`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

string_enum! {
    /// O papel da pessoa no quadro privado: só documenta os valores, o fio é texto.
    pub enum BoardRoleName {
        Viewer = "viewer",
        Editor = "editor",
        Admin = "admin",
    }
}

string_enum! {
    /// Quem vê o quadro: só documenta os valores, o fio é texto.
    pub enum BoardVisibility {
        Organization = "organization",
        Members = "members",
    }
}

/// Um quadro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsBoard {
    /// Tipos de cartão aceitos. Vazio = todos os da organização.
    pub allowed_type_ids: Vec<String>,
    /// Cartão fechado há mais de N dias sai do Kanban. `null` = nunca.
    pub archive_after_days: Option<i32>,
    /// Arquivado em (RFC 3339). `null` = ativo.
    pub archived_at: Option<DateTime<Utc>>,
    /// Cartões vivos no quadro.
    pub card_count: i32,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que criou.
    pub created_by: String,
    /// Tipo que o cartão novo recebe sem escolher.
    pub default_type_id: Option<String>,
    /// Descrição.
    pub description: String,
    /// Id (Snowflake).
    pub id: String,
    /// Nome.
    pub name: String,
    /// Organização dona.
    pub organization_id: String,
    /// O processo (situações e status) que dá as colunas. `null` no quadro
    /// embutido de um módulo.
    pub process_id: Option<String>,
    /// Raias do Kanban: `none`, `assignee`, `type` ou `field`.
    pub swimlane_by: String,
    /// O campo das raias, com `swimlane_by = field`.
    pub swimlane_field_id: Option<String>,
    /// Modelo de que nasceu.
    pub template_key: Option<String>,
    /// Unidade (área) dona do quadro.
    pub unit_id: String,
    /// Última mudança (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// `organization` (quem tem o escopo vê) ou `members` (só a lista do quadro).
    pub visibility: BoardVisibility,
}

/// Um quadro com as colunas e o papel de quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsBoardDetail {
    /// O quadro.
    pub board: Option<BoardsBoard>,
    /// As colunas vivas, na ordem.
    pub columns: Vec<BoardsColumn>,
    /// `viewer`, `editor` ou `admin` no quadro privado. `null` no da organização.
    pub my_role: Option<BoardRoleName>,
    /// O processo do quadro, com situações, status e regras.
    pub process: Option<BoardsProcess>,
    /// Quem pede pode mexer nos cartões.
    pub writable: bool,
}

/// Mudança de quadro. Campo ausente fica como está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsBoardUpdate {
    /// Tipos aceitos (a lista inteira). Vazio = todos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub allowed_type_ids: Nullable<Vec<String>>,
    /// Tipo padrão. Vazio = nenhum.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_type_id: Nullable<String>,
    /// Descrição nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Nome novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Unidade nova (no alcance de quem muda).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit_id: Nullable<String>,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// `organization` ou `members`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub visibility: Nullable<BoardVisibility>,
}

impl BoardsBoardUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self {
            version,
            allowed_type_ids: Nullable::Absent,
            default_type_id: Nullable::Absent,
            description: Nullable::Absent,
            name: Nullable::Absent,
            unit_id: Nullable::Absent,
            visibility: Nullable::Absent,
        }
    }

    /// Preenche `allowed_type_ids`.
    #[must_use]
    #[inline]
    pub fn allowed_type_ids(mut self, allowed_type_ids: impl Into<Nullable<Vec<String>>>) -> Self {
        self.allowed_type_ids = allowed_type_ids.into();
        self
    }

    /// Preenche `default_type_id`.
    #[must_use]
    #[inline]
    pub fn default_type_id(mut self, default_type_id: impl Into<Nullable<String>>) -> Self {
        self.default_type_id = default_type_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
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

    /// Preenche `visibility`.
    #[must_use]
    #[inline]
    pub fn visibility(mut self, visibility: impl Into<Nullable<BoardVisibility>>) -> Self {
        self.visibility = visibility.into();
        self
    }
}

/// Página de quadros.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsBoardsPage {
    /// Os quadros.
    pub items: Vec<BoardsBoard>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for BoardsBoardsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BoardsBoardsPage {
    type Item = BoardsBoard;
    fn into_items(self) -> Vec<BoardsBoard> {
        self.items
    }
}

/// Um cartão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCard {
    /// Responsáveis.
    pub assignee_ids: Vec<String>,
    /// Quadro atual.
    pub board_id: String,
    /// Entrou na coluna atual em (RFC 3339).
    pub column_entered_at: DateTime<Utc>,
    /// Coluna atual.
    pub column_id: String,
    /// Concluído em (coluna `done`).
    pub completed_at: Option<DateTime<Utc>>,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Membro que criou.
    pub created_by: Option<String>,
    /// Descrição.
    pub description: String,
    /// Prazo (RFC 3339).
    pub due_at: Option<DateTime<Utc>>,
    /// Id (Snowflake).
    pub id: String,
    /// Número curto da organização (`#42`): não muda ao trocar de quadro.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Posição na coluna (ordem lexicográfica).
    pub rank: String,
    /// Sequência do histórico.
    #[serde(with = "crate::wire::exact")]
    pub seq: i64,
    /// Início (RFC 3339).
    pub start_at: Option<DateTime<Utc>>,
    /// Título.
    pub title: String,
    /// Tipo.
    pub type_id: String,
    /// Unidade (área).
    pub unit_id: String,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
    /// Os campos personalizados preenchidos.
    pub values: Vec<BoardsFieldValue>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma linha do histórico do cartão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCardEvent {
    /// Quem fez. `null` = o sistema.
    pub actor_member_id: Option<String>,
    /// Quadro de origem (transferência).
    pub from_board_id: Option<String>,
    /// Nome do quadro de origem na hora.
    pub from_board_name: Option<String>,
    /// Coluna de origem.
    pub from_column_id: Option<String>,
    /// Nome da coluna de origem na hora.
    pub from_column_name: Option<String>,
    /// Situação de origem.
    pub from_situation_id: Option<String>,
    /// Nome da situação de origem na hora.
    pub from_situation_name: Option<String>,
    /// Id.
    pub id: String,
    /// `created`, `moved`, `transferred`, `title_changed` etc.
    pub kind: CardEventKindName,
    /// Quando (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// O motivo escolhido ao entrar no status.
    pub reason_label: Option<String>,
    /// O texto livre do motivo.
    pub reason_text: Option<String>,
    /// Sequência no cartão.
    #[serde(with = "crate::wire::exact")]
    pub seq: i64,
    /// Resumo legível.
    pub summary: String,
    /// Coluna de destino.
    pub to_column_id: Option<String>,
    /// Nome da coluna de destino na hora.
    pub to_column_name: Option<String>,
    /// Situação de destino.
    pub to_situation_id: Option<String>,
    /// Nome da situação de destino na hora.
    pub to_situation_name: Option<String>,
}

/// Mover dentro do quadro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCardMove {
    /// Fica logo depois deste cartão. Vazio = no topo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_card_id: Option<String>,
    /// Coluna de destino.
    pub column_id: String,
    /// O motivo, quando o status de destino pede.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_id: Option<String>,
    /// O texto livre do motivo, quando a opção pede.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_text: Option<String>,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl BoardsCardMove {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(column_id: impl Into<String>, version: i64) -> Self {
        Self {
            column_id: column_id.into(),
            version,
            after_card_id: None,
            reason_id: None,
            reason_text: None,
        }
    }

    /// Preenche `after_card_id`.
    #[must_use]
    #[inline]
    pub fn after_card_id(mut self, after_card_id: impl Into<String>) -> Self {
        self.after_card_id = Some(after_card_id.into());
        self
    }

    /// Preenche `reason_id`.
    #[must_use]
    #[inline]
    pub fn reason_id(mut self, reason_id: impl Into<String>) -> Self {
        self.reason_id = Some(reason_id.into());
        self
    }

    /// Preenche `reason_text`.
    #[must_use]
    #[inline]
    pub fn reason_text(mut self, reason_text: impl Into<String>) -> Self {
        self.reason_text = Some(reason_text.into());
        self
    }
}

/// Levar para outro quadro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCardTransfer {
    /// Quadro de destino.
    pub board_id: String,
    /// Coluna de destino. Vazio = a primeira aberta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_id: Option<String>,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl BoardsCardTransfer {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(board_id: impl Into<String>, version: i64) -> Self {
        Self {
            board_id: board_id.into(),
            version,
            column_id: None,
        }
    }

    /// Preenche `column_id`.
    #[must_use]
    #[inline]
    pub fn column_id(mut self, column_id: impl Into<String>) -> Self {
        self.column_id = Some(column_id.into());
        self
    }
}

/// Um tipo de cartão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCardType {
    /// Cor.
    pub color: String,
    /// Descrição.
    pub description: String,
    /// Ícone.
    pub icon: String,
    /// Id.
    pub id: String,
    /// `task`, `bug`, `story`, `epic` nos semeados; `null` nos criados.
    pub key: Option<String>,
    /// Nome.
    pub name: String,
    /// Ordem.
    pub position: i32,
    /// Aposentado em. `null` = em uso.
    pub retired_at: Option<DateTime<Utc>>,
}

/// Mudança de tipo. Campo ausente fica como está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BoardsCardTypeUpdate {
    /// Cor nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub color: Nullable<String>,
    /// Descrição nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Ícone novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icon: Nullable<String>,
    /// Nome novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Posição nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub position: Nullable<i32>,
    /// `true` aposenta, `false` volta a usar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub retired: Nullable<bool>,
}

impl BoardsCardTypeUpdate {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            color: Nullable::Absent,
            description: Nullable::Absent,
            icon: Nullable::Absent,
            name: Nullable::Absent,
            position: Nullable::Absent,
            retired: Nullable::Absent,
        }
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<Nullable<String>>) -> Self {
        self.color = color.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `icon`.
    #[must_use]
    #[inline]
    pub fn icon(mut self, icon: impl Into<Nullable<String>>) -> Self {
        self.icon = icon.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `position`.
    #[must_use]
    #[inline]
    pub fn position(mut self, position: impl Into<Nullable<i32>>) -> Self {
        self.position = position.into();
        self
    }

    /// Preenche `retired`.
    #[must_use]
    #[inline]
    pub fn retired(mut self, retired: impl Into<Nullable<bool>>) -> Self {
        self.retired = retired.into();
        self
    }
}

/// Os tipos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCardTypes {
    /// Os tipos, na ordem.
    pub items: Vec<BoardsCardType>,
}

/// Mudança de cartão. Campo ausente fica como está; `""` em prazo e início limpa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCardUpdate {
    /// Responsáveis (a lista inteira).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub assignee_ids: Nullable<Vec<String>>,
    /// Descrição nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Prazo novo. `""` limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_at: Nullable<String>,
    /// Início novo. `""` limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub start_at: Nullable<String>,
    /// Título novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
    /// Tipo novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub type_id: Nullable<String>,
    /// Unidade nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit_id: Nullable<String>,
    /// Só os campos que mudam. Valor vazio limpa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<BoardsFieldValue>>,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl BoardsCardUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self {
            version,
            assignee_ids: Nullable::Absent,
            description: Nullable::Absent,
            due_at: Nullable::Absent,
            start_at: Nullable::Absent,
            title: Nullable::Absent,
            type_id: Nullable::Absent,
            unit_id: Nullable::Absent,
            values: None,
        }
    }

    /// Preenche `assignee_ids`.
    #[must_use]
    #[inline]
    pub fn assignee_ids(mut self, assignee_ids: impl Into<Nullable<Vec<String>>>) -> Self {
        self.assignee_ids = assignee_ids.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `due_at`.
    #[must_use]
    #[inline]
    pub fn due_at(mut self, due_at: impl Into<Nullable<String>>) -> Self {
        self.due_at = due_at.into();
        self
    }

    /// Preenche `start_at`.
    #[must_use]
    #[inline]
    pub fn start_at(mut self, start_at: impl Into<Nullable<String>>) -> Self {
        self.start_at = start_at.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }

    /// Preenche `type_id`.
    #[must_use]
    #[inline]
    pub fn type_id(mut self, type_id: impl Into<Nullable<String>>) -> Self {
        self.type_id = type_id.into();
        self
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<Nullable<String>>) -> Self {
        self.unit_id = unit_id.into();
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<BoardsFieldValue>>) -> Self {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

/// Página de cartões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsCardsPage {
    /// Os cartões, na ordem da coluna.
    pub items: Vec<BoardsCard>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for BoardsCardsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BoardsCardsPage {
    type Item = BoardsCard;
    fn into_items(self) -> Vec<BoardsCard> {
        self.items
    }
}

/// Uma coluna.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsColumn {
    /// Cartões vivos na coluna.
    pub card_count: i32,
    /// Cor da paleta.
    pub color: String,
    /// Oculta do Kanban (volta sozinha quando um cartão chega).
    pub hidden: bool,
    /// Id (Snowflake).
    pub id: String,
    /// `open`, `done`, `won` ou `lost` (os três últimos fecham o cartão).
    pub kind: ColumnKindName,
    /// Nome.
    pub name: String,
    /// Posição (0 = primeira).
    pub position: i32,
    /// Cartão parado há mais de N dias ganha o aviso. `null` = sem aviso.
    pub stale_after_days: Option<i32>,
    /// O status do processo que a coluna mostra. `null` na coluna solta.
    pub status_id: Option<String>,
    /// Limite de cartões (WIP). `null` = sem limite.
    pub wip_limit: Option<i32>,
}

/// Uma coluna nova. A mudança é o `UpdateColumnBody`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsColumnDraft {
    /// Cor. Vazio = cinza.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// `open` (padrão), `done`, `won` ou `lost`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ColumnKindName>,
    /// Nome.
    pub name: String,
    /// Limite de cartões. 0 ou ausente = sem limite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wip_limit: Option<i32>,
}

impl BoardsColumnDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: None,
            kind: None,
            wip_limit: None,
        }
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Preenche `kind`.
    #[must_use]
    #[inline]
    pub fn kind(mut self, kind: ColumnKindName) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Preenche `wip_limit`.
    #[must_use]
    #[inline]
    pub fn wip_limit(mut self, wip_limit: i32) -> Self {
        self.wip_limit = Some(wip_limit);
        self
    }
}

/// A ordem das colunas (a permutação inteira).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsColumnOrder {
    /// Os ids de todas as colunas vivas, na ordem nova.
    pub column_ids: Vec<String>,
}

impl BoardsColumnOrder {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(column_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            column_ids: column_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// A mudança de uma coluna: o campo ausente não muda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BoardsColumnUpdate {
    /// Cor. Vazio = cinza. No quadro com processo, só a atual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub color: Nullable<String>,
    /// Oculta do Kanban (a coluna com cartão não oculta).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub hidden: Nullable<bool>,
    /// `open`, `done`, `won` ou `lost`. No quadro com processo, só o atual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub kind: Nullable<ColumnKindName>,
    /// Nome. No quadro com processo, só o atual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Aviso de cartão parado há mais de N dias. 0 = sem aviso.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub stale_after_days: Nullable<i32>,
    /// Limite de cartões. 0 = sem limite.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub wip_limit: Nullable<i32>,
}

impl BoardsColumnUpdate {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            color: Nullable::Absent,
            hidden: Nullable::Absent,
            kind: Nullable::Absent,
            name: Nullable::Absent,
            stale_after_days: Nullable::Absent,
            wip_limit: Nullable::Absent,
        }
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<Nullable<String>>) -> Self {
        self.color = color.into();
        self
    }

    /// Preenche `hidden`.
    #[must_use]
    #[inline]
    pub fn hidden(mut self, hidden: impl Into<Nullable<bool>>) -> Self {
        self.hidden = hidden.into();
        self
    }

    /// Preenche `kind`.
    #[must_use]
    #[inline]
    pub fn kind(mut self, kind: impl Into<Nullable<ColumnKindName>>) -> Self {
        self.kind = kind.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `stale_after_days`.
    #[must_use]
    #[inline]
    pub fn stale_after_days(mut self, stale_after_days: impl Into<Nullable<i32>>) -> Self {
        self.stale_after_days = stale_after_days.into();
        self
    }

    /// Preenche `wip_limit`.
    #[must_use]
    #[inline]
    pub fn wip_limit(mut self, wip_limit: impl Into<Nullable<i32>>) -> Self {
        self.wip_limit = wip_limit.into();
        self
    }
}

/// Filtro opcional do "esvaziar lixeira". Sem corpo = tudo que a pessoa vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BoardsEmptyTrashBody {
    /// Só deste quadro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub board_id: Nullable<String>,
    /// Só deste tipo: `board`, `column`, `card`, `card_type` ou `field`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub kind: Nullable<TrashKindName>,
}

impl BoardsEmptyTrashBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            board_id: Nullable::Absent,
            kind: Nullable::Absent,
        }
    }

    /// Preenche `board_id`.
    #[must_use]
    #[inline]
    pub fn board_id(mut self, board_id: impl Into<Nullable<String>>) -> Self {
        self.board_id = board_id.into();
        self
    }

    /// Preenche `kind`.
    #[must_use]
    #[inline]
    pub fn kind(mut self, kind: impl Into<Nullable<TrashKindName>>) -> Self {
        self.kind = kind.into();
        self
    }
}

/// Resultado do "esvaziar lixeira".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsEmptyTrashResult {
    /// `true` quando sobrou item além do teto de uma chamada (1000): chame de
    /// novo.
    pub has_more: bool,
    /// Quantos itens sumiram de vez.
    pub purged: i32,
    /// Quantos ficaram: sem permissão, cartão de referência ou restaurado no
    /// meio.
    pub skipped: i32,
}

/// Um campo personalizado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsField {
    /// Descrição.
    pub description: String,
    /// Id.
    pub id: String,
    /// Chave estável (o Flow e o filtro leem por ela).
    pub key: String,
    /// `text`, `number`, `date`, `select`, `multi`, `person`, `checkbox` ou `link`.
    pub kind: FieldKindName,
    /// Nome.
    pub name: String,
    /// As opções da seleção.
    pub options: Vec<BoardsFieldOption>,
    /// Ordem.
    pub position: i32,
    /// Unidade do número (`R$`, `h`).
    pub unit: String,
}

/// Uma opção de campo de seleção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsFieldOption {
    /// Cor. Vazio = cinza.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Chave da opção. Vazia na nova (o serviço dá).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Texto.
    pub label: String,
}

impl BoardsFieldOption {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            color: None,
            id: None,
        }
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Preenche `id`.
    #[must_use]
    #[inline]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// A mudança do campo (o tipo não muda). O campo ausente não muda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BoardsFieldUpdate {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Nome.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Opções da seleção. Presente (mesmo vazia) troca a lista inteira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub options: Nullable<Vec<BoardsFieldOption>>,
    /// Ordem. Ausente = a mesma.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub position: Nullable<i32>,
    /// Unidade do número.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit: Nullable<String>,
}

impl BoardsFieldUpdate {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: Nullable::Absent,
            name: Nullable::Absent,
            options: Nullable::Absent,
            position: Nullable::Absent,
            unit: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `options`.
    #[must_use]
    #[inline]
    pub fn options(mut self, options: impl Into<Nullable<Vec<BoardsFieldOption>>>) -> Self {
        self.options = options.into();
        self
    }

    /// Preenche `position`.
    #[must_use]
    #[inline]
    pub fn position(mut self, position: impl Into<Nullable<i32>>) -> Self {
        self.position = position.into();
        self
    }

    /// Preenche `unit`.
    #[must_use]
    #[inline]
    pub fn unit(mut self, unit: impl Into<Nullable<String>>) -> Self {
        self.unit = unit.into();
        self
    }
}

/// O valor de um campo personalizado, em texto: número com ponto, data
/// `AAAA-MM-DD`, caixa `true`/`false`, pessoas e opções separadas por vírgula.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsFieldValue {
    /// O campo.
    pub field_id: String,
    /// O valor. Vazio limpa.
    pub value: String,
}

impl BoardsFieldValue {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(field_id: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            field_id: field_id.into(),
            value: value.into(),
        }
    }
}

/// Os campos da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsFields {
    /// Na ordem.
    pub items: Vec<BoardsField>,
}

/// Página do histórico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsHistoryPage {
    /// Do mais novo para o mais velho.
    pub items: Vec<BoardsCardEvent>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for BoardsHistoryPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BoardsHistoryPage {
    type Item = BoardsCardEvent;
    fn into_items(self) -> Vec<BoardsCardEvent> {
        self.items
    }
}

/// Um membro do quadro privado.
///
/// Só de saída.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsMember {
    /// Vínculo da pessoa na organização.
    pub member_id: String,
    /// Nome da pessoa.
    pub name: String,
    /// `viewer`, `editor` ou `admin`.
    pub role: BoardRoleName,
}

/// Um membro pedido na troca da lista de membros do quadro privado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsMemberInput {
    /// Vínculo da pessoa na organização.
    pub member_id: String,
    /// `viewer`, `editor` ou `admin`.
    pub role: BoardRoleName,
}

impl BoardsMemberInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>, role: BoardRoleName) -> Self {
        Self {
            member_id: member_id.into(),
            role,
        }
    }
}

/// Os membros.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsMembers {
    /// Os membros com o papel.
    pub items: Vec<BoardsMember>,
}

/// Os membros do quadro privado (a lista inteira).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsMembersUpdate {
    /// Os membros com o papel. Precisa sobrar um `admin`.
    pub members: Vec<BoardsMemberInput>,
}

impl BoardsMembersUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(members: impl IntoIterator<Item = impl Into<BoardsMemberInput>>) -> Self {
        Self {
            members: members.into_iter().map(Into::into).collect(),
        }
    }
}

/// Um quadro novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsNewBoard {
    /// Tipos aceitos. Vazio = todos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_type_ids: Option<Vec<String>>,
    /// Tipo padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_type_id: Option<String>,
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome.
    pub name: String,
    /// Um processo da organização; vence `template_key`. Vazio = o padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_id: Option<String>,
    /// Modelo (`kanban`, `sprint`). Vazio = o padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_key: Option<String>,
    /// Unidade dona (obrigatória, no alcance de quem cria).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<String>,
    /// `organization` (padrão) ou `members`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<BoardVisibility>,
}

impl BoardsNewBoard {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            allowed_type_ids: None,
            default_type_id: None,
            description: None,
            process_id: None,
            template_key: None,
            unit_id: None,
            visibility: None,
        }
    }

    /// Preenche `allowed_type_ids`.
    #[must_use]
    #[inline]
    pub fn allowed_type_ids(
        mut self,
        allowed_type_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.allowed_type_ids = Some(allowed_type_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `default_type_id`.
    #[must_use]
    #[inline]
    pub fn default_type_id(mut self, default_type_id: impl Into<String>) -> Self {
        self.default_type_id = Some(default_type_id.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `process_id`.
    #[must_use]
    #[inline]
    pub fn process_id(mut self, process_id: impl Into<String>) -> Self {
        self.process_id = Some(process_id.into());
        self
    }

    /// Preenche `template_key`.
    #[must_use]
    #[inline]
    pub fn template_key(mut self, template_key: impl Into<String>) -> Self {
        self.template_key = Some(template_key.into());
        self
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<String>) -> Self {
        self.unit_id = Some(unit_id.into());
        self
    }

    /// Preenche `visibility`.
    #[must_use]
    #[inline]
    pub fn visibility(mut self, visibility: BoardVisibility) -> Self {
        self.visibility = Some(visibility);
        self
    }
}

/// Um cartão novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsNewCard {
    /// Responsáveis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee_ids: Option<Vec<String>>,
    /// Coluna. Vazio = a primeira aberta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_id: Option<String>,
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Prazo (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_at: Option<String>,
    /// Início (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
    /// Título.
    pub title: String,
    /// Tipo. Vazio = o padrão do quadro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_id: Option<String>,
    /// Unidade. Vazio = a do quadro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<String>,
    /// Campos personalizados. O obrigatório do tipo precisa vir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<BoardsFieldValue>>,
}

impl BoardsNewCard {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            assignee_ids: None,
            column_id: None,
            description: None,
            due_at: None,
            start_at: None,
            type_id: None,
            unit_id: None,
            values: None,
        }
    }

    /// Preenche `assignee_ids`.
    #[must_use]
    #[inline]
    pub fn assignee_ids(
        mut self,
        assignee_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.assignee_ids = Some(assignee_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `column_id`.
    #[must_use]
    #[inline]
    pub fn column_id(mut self, column_id: impl Into<String>) -> Self {
        self.column_id = Some(column_id.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `due_at`.
    #[must_use]
    #[inline]
    pub fn due_at(mut self, due_at: impl Into<String>) -> Self {
        self.due_at = Some(due_at.into());
        self
    }

    /// Preenche `start_at`.
    #[must_use]
    #[inline]
    pub fn start_at(mut self, start_at: impl Into<String>) -> Self {
        self.start_at = Some(start_at.into());
        self
    }

    /// Preenche `type_id`.
    #[must_use]
    #[inline]
    pub fn type_id(mut self, type_id: impl Into<String>) -> Self {
        self.type_id = Some(type_id.into());
        self
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<String>) -> Self {
        self.unit_id = Some(unit_id.into());
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<BoardsFieldValue>>) -> Self {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

/// Um tipo novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsNewCardType {
    /// Cor. Vazio = cinza.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Ícone. Vazio = `check`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Nome.
    pub name: String,
}

impl BoardsNewCardType {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: None,
            description: None,
            icon: None,
        }
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `icon`.
    #[must_use]
    #[inline]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// Um campo novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsNewField {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `text`, `number`, `date`, `select`, `multi`, `person`, `checkbox` ou `link`.
    pub kind: FieldKindName,
    /// Nome.
    pub name: String,
    /// Opções da seleção.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<BoardsFieldOption>>,
    /// Ordem. Ausente = no fim.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub position: Nullable<i32>,
    /// Unidade do número.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

impl BoardsNewField {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: FieldKindName, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            description: None,
            options: None,
            position: Nullable::Absent,
            unit: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `options`.
    #[must_use]
    #[inline]
    pub fn options(
        mut self,
        options: impl IntoIterator<Item = impl Into<BoardsFieldOption>>,
    ) -> Self {
        self.options = Some(options.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `position`.
    #[must_use]
    #[inline]
    pub fn position(mut self, position: impl Into<Nullable<i32>>) -> Self {
        self.position = position.into();
        self
    }

    /// Preenche `unit`.
    #[must_use]
    #[inline]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }
}

/// Um processo novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsNewProcess {
    /// Copia um processo da organização em vez do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_of: Option<String>,
    /// Nome.
    pub name: String,
    /// Modelo de partida (`default`, `kanban`, `sprint`...). Vazio = `default`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_key: Option<String>,
}

impl BoardsNewProcess {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            copy_of: None,
            template_key: None,
        }
    }

    /// Preenche `copy_of`.
    #[must_use]
    #[inline]
    pub fn copy_of(mut self, copy_of: impl Into<String>) -> Self {
        self.copy_of = Some(copy_of.into());
        self
    }

    /// Preenche `template_key`.
    #[must_use]
    #[inline]
    pub fn template_key(mut self, template_key: impl Into<String>) -> Self {
        self.template_key = Some(template_key.into());
        self
    }
}

/// Um processo com tudo dentro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsProcess {
    /// Quadros vivos que usam o processo.
    pub board_count: i32,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// De qual situação medir o ciclo.
    pub cycle_from_situation_id: Option<String>,
    /// Até qual situação medir o ciclo.
    pub cycle_to_situation_id: Option<String>,
    /// Descrição.
    pub description: String,
    /// Id.
    pub id: String,
    /// O padrão da organização (o quadro novo sem escolha usa este).
    pub is_default: bool,
    /// Nome.
    pub name: String,
    /// `boards` no processo da empresa.
    pub owner_module: String,
    /// As situações, na ordem.
    pub situations: Vec<BoardsSituation>,
    /// Os status, na ordem do processo (situação, depois status).
    pub statuses: Vec<BoardsStatus>,
    /// O modelo de que nasceu.
    pub template_key: Option<String>,
    /// Transições permitidas. Vazio = qualquer status vai para qualquer outro.
    pub transitions: Vec<BoardsTransition>,
    /// Última mudança (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O processo inteiro (salvar é mandar o documento todo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsProcessSave {
    /// Chave da situação de início do ciclo. Vazio nas duas = sem par.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle_from: Option<String>,
    /// Chave da situação de fim do ciclo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle_to: Option<String>,
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Destino dos cartões de cada status apagado que tem cartão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destinations: Option<Vec<BoardsStatusDestination>>,
    /// Nome.
    pub name: String,
    /// As situações, na ordem.
    pub situations: Vec<BoardsSituationDraft>,
    /// Os status, na ordem dentro de cada situação.
    pub statuses: Vec<BoardsStatusDraft>,
    /// Transições permitidas, pelas chaves. Vazio = livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transitions: Option<Vec<BoardsTransition>>,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl BoardsProcessSave {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        name: impl Into<String>,
        situations: impl IntoIterator<Item = impl Into<BoardsSituationDraft>>,
        statuses: impl IntoIterator<Item = impl Into<BoardsStatusDraft>>,
        version: i64,
    ) -> Self {
        Self {
            name: name.into(),
            situations: situations.into_iter().map(Into::into).collect(),
            statuses: statuses.into_iter().map(Into::into).collect(),
            version,
            cycle_from: None,
            cycle_to: None,
            description: None,
            destinations: None,
            transitions: None,
        }
    }

    /// Preenche `cycle_from`.
    #[must_use]
    #[inline]
    pub fn cycle_from(mut self, cycle_from: impl Into<String>) -> Self {
        self.cycle_from = Some(cycle_from.into());
        self
    }

    /// Preenche `cycle_to`.
    #[must_use]
    #[inline]
    pub fn cycle_to(mut self, cycle_to: impl Into<String>) -> Self {
        self.cycle_to = Some(cycle_to.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `destinations`.
    #[must_use]
    #[inline]
    pub fn destinations(
        mut self,
        destinations: impl IntoIterator<Item = impl Into<BoardsStatusDestination>>,
    ) -> Self {
        self.destinations = Some(destinations.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `transitions`.
    #[must_use]
    #[inline]
    pub fn transitions(
        mut self,
        transitions: impl IntoIterator<Item = impl Into<BoardsTransition>>,
    ) -> Self {
        self.transitions = Some(transitions.into_iter().map(Into::into).collect());
        self
    }
}

/// A troca de processo do quadro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsProcessSwap {
    /// O mapa. O que faltar vai para o status de mesmo nome, e o resto para
    /// o primeiro status aberto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mapping: Option<Vec<BoardsStatusMapping>>,
    /// O processo novo.
    pub process_id: String,
    /// A versão lida do quadro. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl BoardsProcessSwap {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(process_id: impl Into<String>, version: i64) -> Self {
        Self {
            process_id: process_id.into(),
            version,
            mapping: None,
        }
    }

    /// Preenche `mapping`.
    #[must_use]
    #[inline]
    pub fn mapping(
        mut self,
        mapping: impl IntoIterator<Item = impl Into<BoardsStatusMapping>>,
    ) -> Self {
        self.mapping = Some(mapping.into_iter().map(Into::into).collect());
        self
    }
}

/// Os processos da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsProcesses {
    /// O padrão primeiro, depois pelo nome.
    pub items: Vec<BoardsProcess>,
}

/// Uma opção de motivo do rascunho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsReasonDraft {
    /// O id, na que já existe. Vazio = nova.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Texto.
    pub label: String,
    /// Pede um texto livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_text: Option<bool>,
}

impl BoardsReasonDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            id: None,
            needs_text: None,
        }
    }

    /// Preenche `id`.
    #[must_use]
    #[inline]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Preenche `needs_text`.
    #[must_use]
    #[inline]
    pub fn needs_text(mut self, needs_text: bool) -> Self {
        self.needs_text = Some(needs_text);
        self
    }
}

/// Raias e regra de arquivamento. Campo ausente fica como está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsSettingsUpdate {
    /// Cartão fechado há mais de N dias sai do Kanban. 0 desliga.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub archive_after_days: Nullable<i32>,
    /// `none`, `assignee`, `type` ou `field`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub swimlane_by: Nullable<String>,
    /// O campo das raias (seleção ou pessoa), com `swimlane_by = field`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub swimlane_field_id: Nullable<String>,
    /// A versão lida do quadro. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl BoardsSettingsUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self {
            version,
            archive_after_days: Nullable::Absent,
            swimlane_by: Nullable::Absent,
            swimlane_field_id: Nullable::Absent,
        }
    }

    /// Preenche `archive_after_days`.
    #[must_use]
    #[inline]
    pub fn archive_after_days(mut self, archive_after_days: impl Into<Nullable<i32>>) -> Self {
        self.archive_after_days = archive_after_days.into();
        self
    }

    /// Preenche `swimlane_by`.
    #[must_use]
    #[inline]
    pub fn swimlane_by(mut self, swimlane_by: impl Into<Nullable<String>>) -> Self {
        self.swimlane_by = swimlane_by.into();
        self
    }

    /// Preenche `swimlane_field_id`.
    #[must_use]
    #[inline]
    pub fn swimlane_field_id(mut self, swimlane_field_id: impl Into<Nullable<String>>) -> Self {
        self.swimlane_field_id = swimlane_field_id.into();
        self
    }
}

/// Uma situação do processo: o que o negócio mede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsSituation {
    /// Cor da paleta.
    pub color: String,
    /// Id.
    pub id: String,
    /// Nome (`Aberto`, `Em progresso`).
    pub name: String,
    /// Posição (0 = primeira).
    pub position: i32,
}

/// Uma situação do rascunho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsSituationDraft {
    /// Cor. Vazio = cinza.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// O id, na que já existe; qualquer chave única na nova.
    pub key: String,
    /// Nome.
    pub name: String,
}

impl BoardsSituationDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            color: None,
        }
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// Um status do processo: a coluna do quadro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsStatus {
    /// O cartão conta como fechado ao entrar.
    pub closes_card: bool,
    /// Cor da paleta.
    pub color: String,
    /// Id.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Posição dentro da situação.
    pub position: i32,
    /// As opções de motivo.
    pub reasons: Vec<BoardsStatusReason>,
    /// Campos que o cartão precisa ter preenchidos para entrar.
    pub required_field_ids: Vec<String>,
    /// Entrar pede um motivo da lista.
    pub requires_reason: bool,
    /// A situação a que pertence.
    pub situation_id: String,
    /// Chave imutável do módulo dono (`won`, `lost`). `null` no da empresa.
    pub system_key: Option<String>,
}

/// Para onde vão os cartões de um status apagado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsStatusDestination {
    /// O status que sai.
    pub status_id: String,
    /// A chave do status que recebe.
    pub to: String,
}

impl BoardsStatusDestination {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status_id: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            status_id: status_id.into(),
            to: to.into(),
        }
    }
}

/// Um status do rascunho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsStatusDraft {
    /// O cartão conta como fechado ao entrar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closes_card: Option<bool>,
    /// Cor. Vazio = cinza.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// O id, no que já existe; qualquer chave única no novo.
    pub key: String,
    /// Nome.
    pub name: String,
    /// As opções de motivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasons: Option<Vec<BoardsReasonDraft>>,
    /// Campos obrigatórios para entrar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_field_ids: Option<Vec<String>>,
    /// Entrar pede um motivo da lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires_reason: Option<bool>,
    /// A chave da situação.
    pub situation_key: String,
}

impl BoardsStatusDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        situation_key: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            situation_key: situation_key.into(),
            closes_card: None,
            color: None,
            reasons: None,
            required_field_ids: None,
            requires_reason: None,
        }
    }

    /// Preenche `closes_card`.
    #[must_use]
    #[inline]
    pub fn closes_card(mut self, closes_card: bool) -> Self {
        self.closes_card = Some(closes_card);
        self
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Preenche `reasons`.
    #[must_use]
    #[inline]
    pub fn reasons(
        mut self,
        reasons: impl IntoIterator<Item = impl Into<BoardsReasonDraft>>,
    ) -> Self {
        self.reasons = Some(reasons.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `required_field_ids`.
    #[must_use]
    #[inline]
    pub fn required_field_ids(
        mut self,
        required_field_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.required_field_ids = Some(required_field_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `requires_reason`.
    #[must_use]
    #[inline]
    pub fn requires_reason(mut self, requires_reason: bool) -> Self {
        self.requires_reason = Some(requires_reason);
        self
    }
}

/// Status antigo para status novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsStatusMapping {
    /// Status do processo atual.
    pub from: String,
    /// Status do processo novo.
    pub to: String,
}

impl BoardsStatusMapping {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
        }
    }
}

/// Uma opção de motivo do status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsStatusReason {
    /// Id.
    pub id: String,
    /// Texto da opção.
    pub label: String,
    /// Pede um texto livre além da opção.
    pub needs_text: bool,
}

/// Um modelo de quadro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTemplate {
    /// As colunas (status) com que o quadro nasce.
    pub columns: Vec<BoardsTemplateColumn>,
    /// Para que serve.
    pub description: String,
    /// Chave (`kanban`, `sprint`).
    pub key: String,
    /// Nome.
    pub name: String,
    /// As situações, na ordem.
    pub situations: Vec<String>,
}

/// Uma coluna de modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTemplateColumn {
    /// Cor.
    pub color: String,
    /// `open`, `done`, `won` ou `lost`.
    pub kind: ColumnKindName,
    /// Nome.
    pub name: String,
    /// A situação do processo a que o status pertence.
    pub situation: String,
}

/// Os modelos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTemplates {
    /// Os modelos, na ordem de exibição.
    pub items: Vec<BoardsTemplate>,
}

/// Uma transição permitida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTransition {
    /// De qual status (no rascunho, a chave).
    pub from: String,
    /// Para qual status (no rascunho, a chave).
    pub to: String,
}

impl BoardsTransition {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
        }
    }
}

/// Um item da lixeira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTrashItem {
    /// Quadro a que pertence.
    pub board_id: Option<String>,
    /// Nome do quadro.
    pub board_name: Option<String>,
    /// Quando.
    pub deleted_at: DateTime<Utc>,
    /// Quem apagou.
    pub deleted_by: Option<String>,
    /// Id.
    pub id: String,
    /// `board`, `column`, `card`, `card_type` ou `field`.
    pub kind: TrashKindName,
    /// Nome ou título.
    pub name: String,
    /// O módulo dono do cartão de referência (`marketing`); `null` no que é
    /// do próprio Quadros. A tela mostra "restaure pelo" dono.
    pub owner_module: Option<String>,
    /// Quando some de vez.
    pub purge_at: DateTime<Utc>,
    /// Dá para restaurar por aqui. Não dá no cartão de um quadro na lixeira
    /// (restaure o quadro) nem no cartão de referência (restaure pelo dono).
    pub restorable: bool,
}

/// Página da lixeira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTrashPage {
    /// Pelo que some primeiro.
    pub items: Vec<BoardsTrashItem>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for BoardsTrashPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BoardsTrashPage {
    type Item = BoardsTrashItem;
    fn into_items(self) -> Vec<BoardsTrashItem> {
        self.items
    }
}

/// Recibo da lixeira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTrashReceipt {
    /// O id do que foi para a lixeira.
    pub id: String,
    /// Quando some de vez (RFC 3339): 15 dias depois.
    pub purge_at: DateTime<Utc>,
}

/// Um campo de um tipo de cartão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTypeField {
    /// O campo.
    pub field_id: String,
    /// Obrigatório na criação do cartão desse tipo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// O tipo (ignorado na gravação: vem do caminho).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_id: Option<String>,
}

impl BoardsTypeField {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(field_id: impl Into<String>) -> Self {
        Self {
            field_id: field_id.into(),
            required: None,
            type_id: None,
        }
    }

    /// Preenche `required`.
    #[must_use]
    #[inline]
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Preenche `type_id`.
    #[must_use]
    #[inline]
    pub fn type_id(mut self, type_id: impl Into<String>) -> Self {
        self.type_id = Some(type_id.into());
        self
    }
}

/// Os campos de cada tipo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTypeFields {
    /// Tipo por tipo, na ordem do formulário.
    pub items: Vec<BoardsTypeField>,
}

/// Os campos de um tipo (a lista inteira).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BoardsTypeFieldsUpdate {
    /// Na ordem do formulário.
    pub fields: Vec<BoardsTypeField>,
}

impl BoardsTypeFieldsUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(fields: impl IntoIterator<Item = impl Into<BoardsTypeField>>) -> Self {
        Self {
            fields: fields.into_iter().map(Into::into).collect(),
        }
    }
}

string_enum! {
    /// O que aconteceu no cartão: só documenta os valores, o fio é texto.
    pub enum CardEventKindName {
        Created = "created",
        Placed = "placed",
        Moved = "moved",
        Transferred = "transferred",
        TypeChanged = "type_changed",
        UnitChanged = "unit_changed",
        Assigned = "assigned",
        Unassigned = "unassigned",
        DueChanged = "due_changed",
        TitleChanged = "title_changed",
        FieldChanged = "field_changed",
        Archived = "archived",
        Deleted = "deleted",
        Restored = "restored",
    }
}

string_enum! {
    /// O tipo da coluna: só documenta os valores, o fio é texto.
    pub enum ColumnKindName {
        Open = "open",
        Done = "done",
        Won = "won",
        Lost = "lost",
    }
}

string_enum! {
    /// O tipo do campo personalizado: só documenta os valores, o
    /// fio é texto.
    pub enum FieldKindName {
        Text = "text",
        Number = "number",
        Date = "date",
        Select = "select",
        Multi = "multi",
        Person = "person",
        Checkbox = "checkbox",
        Link = "link",
    }
}

string_enum! {
    /// O que está na lixeira: só documenta os valores, o fio é texto.
    pub enum TrashKindName {
        Board = "board",
        Column = "column",
        Card = "card",
        CardType = "card_type",
        Field = "field",
    }
}
