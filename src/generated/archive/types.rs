//! Tipos do módulo `archive`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Corpo de definição de política de acesso de um arquivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AccessBody {
    /// Organização. Opcional: se vier, tem de ser a da requisição (a da
    /// sessão ou a do `X-Organization-Id`), senão 404 com
    /// `code = organization_not_allowed`. Não muda a organização dona do
    /// arquivo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// `owner` | `people` | `organization` | `tenant`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<ArchiveScopeInput>,
    /// `public` | `private`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub visibility: Nullable<ArchiveVisibilityInput>,
}

impl AccessBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            organization_id: Nullable::Absent,
            scope: Nullable::Absent,
            visibility: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<ArchiveScopeInput>>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Preenche `visibility`.
    #[must_use]
    #[inline]
    pub fn visibility(mut self, visibility: impl Into<Nullable<ArchiveVisibilityInput>>) -> Self {
        self.visibility = visibility.into();
        self
    }
}

string_enum! {
    /// Estado do arquivo: só documenta os valores, o fio é texto.
    pub enum ArchiveFileStatus {
        PendingScan = "pending_scan",
        Ready = "ready",
        Quarantined = "quarantined",
        ScanFailed = "scan_failed",
        Failed = "failed",
        Denied = "denied",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Sujeito da concessão devolvida: só documenta os valores, o
    /// fio é texto.
    pub enum ArchiveGrantSubject {
        Organization = "organization",
        Person = "person",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Permissão do arquivo ou da concessão: só documenta os
    /// valores, o fio é texto.
    pub enum ArchivePermission {
        View = "view",
        Edit = "edit",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Motivo da purga: só documenta os valores, o fio é texto.
    pub enum ArchivePurgeReason {
        Manual = "manual",
        System = "system",
        Retention = "retention",
        Quarantine = "quarantine",
        Cache = "cache",
    }
}

string_enum! {
    /// Decisão gravada na revisão de quarentena: só documenta os
    /// valores, o fio é texto.
    pub enum ArchiveReviewDecision {
        Release = "release",
        Uphold = "uphold",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Decisão pedida na revisão de quarentena: só documenta os
    /// valores, o fio é texto.
    pub enum ArchiveReviewDecisionInput {
        Release = "release",
        Uphold = "uphold",
    }
}

string_enum! {
    /// Veredito da varredura sobreposto na revisão: só documenta
    /// os valores, o fio é texto.
    pub enum ArchiveScanVerdict {
        Clean = "clean",
        Suspicious = "suspicious",
        Malicious = "malicious",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Escopo de acesso devolvido: só documenta os valores, o fio é
    /// texto.
    pub enum ArchiveScope {
        Owner = "owner",
        People = "people",
        Organization = "organization",
        Tenant = "tenant",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Escopo de acesso pedido: só documenta os valores, o fio é texto.
    pub enum ArchiveScopeInput {
        Owner = "owner",
        People = "people",
        Organization = "organization",
        Tenant = "tenant",
    }
}

string_enum! {
    /// Tipo do link de compartilhamento devolvido: só documenta os
    /// valores, o fio é texto.
    pub enum ArchiveShareLinkKind {
        Public = "public",
        SelfValue = "self",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Estado do cofre do tenant: só documenta os valores, o fio é texto.
    pub enum ArchiveVaultStatus {
        Active = "active",
        Suspended = "suspended",
    }
}

string_enum! {
    /// Visibilidade devolvida: só documenta os valores, o fio é
    /// texto.
    pub enum ArchiveVisibility {
        Public = "public",
        Private = "private",
        Unspecified = "unspecified",
    }
}

string_enum! {
    /// Visibilidade pedida: só documenta os valores, o fio é texto.
    pub enum ArchiveVisibilityInput {
        Public = "public",
        Private = "private",
    }
}

/// O espaço de uma categoria de arquivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CategoryUsageDto {
    /// Tamanho lógico dos vivos, em bytes.
    #[serde(with = "crate::wire::exact")]
    pub bytes: i64,
    /// Chave da categoria: `cache_*` (cópia que vence sozinha), `upload_*`
    /// (subido por uma pessoa, pelo tipo) ou a do módulo que anexou
    /// (`fiscal_document`, `conversation_attachment`...).
    pub category: String,
    /// Quantos vivos.
    #[serde(with = "crate::wire::exact")]
    pub files: i64,
    /// Tamanho lógico dos que estão na Lixeira, que também ocupam disco.
    #[serde(with = "crate::wire::exact")]
    pub trash_bytes: i64,
    /// Quantos na Lixeira.
    #[serde(with = "crate::wire::exact")]
    pub trash_files: i64,
}

/// Uma sessao de envio em partes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChunkedUploadDto {
    /// Tipo declarado.
    pub content_type: String,
    /// Abertura (RFC 3339).
    pub created_at: String,
    /// Motivo estavel da falha (so em `failed`): `quota_exceeded`,
    /// `file_too_large`, `upload_failed`...
    pub error_code: String,
    /// Sessao parada ate aqui e apagada com as partes (RFC 3339).
    pub expires_at: String,
    /// O arquivo montado (so em `completed`). Nasce `pending_scan`, como todo
    /// arquivo, ate o veredito da varredura.
    pub file: Option<FileDto>,
    /// Pasta destino (vazio = raiz).
    pub folder_id: String,
    /// Snowflake da sessao.
    pub id: String,
    /// Nome do arquivo.
    pub name: String,
    /// Quantas partes o arquivo tem.
    pub part_count: i32,
    /// Tamanho de toda parte menos a ultima, que leva o resto.
    #[serde(with = "crate::wire::exact")]
    pub part_size: i64,
    /// Indices (a partir de 0) ja recebidos: retomar e mandar so os outros.
    pub received_parts: Vec<i32>,
    /// Tamanho total.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Estado da sessao.
    pub status: ChunkedUploadStatus,
}

string_enum! {
    /// Estado de uma sessao de envio em partes.
    pub enum ChunkedUploadStatus {
        Open = "open",
        Assembling = "assembling",
        Completed = "completed",
        Failed = "failed",
        Aborted = "aborted",
    }
}

/// Corpo de criação de pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateFolderBody {
    /// Nome da pasta (obrigatório, até 255 caracteres). O teto é conferido
    /// pelo `archive`, que diz "folder name too long"; aqui ele só aparece
    /// na spec, para a recusa não mudar de forma.
    pub name: String,
    /// Pasta-mãe (vazio/ausente = raiz do cofre).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
}

impl CreateFolderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            parent_id: Nullable::Absent,
        }
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }
}

/// Resultado de apagar uma pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteFolderDto {
    /// Pastas removidas: a pedida e as subpastas dela.
    #[serde(with = "crate::wire::exact")]
    pub deleted_folders: i64,
    /// Arquivos que foram para a Lixeira (da pasta e das subpastas).
    #[serde(with = "crate::wire::exact")]
    pub trashed_files: i64,
}

/// Metadados do arquivo persistido no cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FileDto {
    /// Checksum SHA-256 (hex).
    pub checksum_sha256: String,
    /// Content-type.
    pub content_type: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quando foi para a lixeira (RFC 3339; `null` = vivo).
    pub deleted_at: Option<DateTime<Utc>>,
    /// Quem mandou para a lixeira (vazio = vivo, ou lixeira anterior ao
    /// registro). `1` é o sistema.
    pub deleted_by_user_id: String,
    /// Pasta que contém o arquivo (vazio = raiz do cofre).
    pub folder_id: String,
    /// Quando o conteúdo foi para o cofre de congelamento (RFC 3339; `null` =
    /// abre normalmente). Congelado aparece na lista e conta na cota,
    /// mas baixar e visualizar respondem 412 com `code = file_frozen` até o
    /// suporte recuperá-lo.
    pub frozen_at: Option<DateTime<Utc>>,
    /// Snowflake do arquivo.
    pub id: String,
    /// Gerenciado pelo sistema (não-deletável por usuário comum).
    pub managed: bool,
    /// Origem do vínculo gerenciado (vazio = não gerenciado).
    pub managed_kind: String,
    /// Id da entidade de origem, em texto decimal (`"0"` = nenhuma). Texto
    /// como os outros ids: o snowflake passa de 2^53 e um número JSON
    /// arredondaria para outro título.
    pub managed_ref_id: String,
    /// Nome do arquivo.
    pub name: String,
    /// Organização de publicação (vazio se não aplicável).
    pub organization_id: String,
    /// Usuário que enviou.
    pub owner_user_id: String,
    /// Permissão: `view` (MVP).
    pub permission: ArchivePermission,
    /// Quando o arquivo bloqueado é apagado de vez se ninguém o liberar nem
    /// excluir antes (RFC 3339; `null` fora da quarentena).
    pub quarantine_purge_at: Option<DateTime<Utc>>,
    /// Quando o arquivo foi bloqueado pela varredura (RFC 3339; `null` fora da
    /// quarentena).
    pub quarantined_at: Option<DateTime<Utc>>,
    /// `true` quando o arquivo ficou pronto SEM passar pelo antivírus, por ser
    /// maior que o teto de varredura (cerca de 2000 MiB; veredito
    /// `skipped_too_large`). Só arquivo do Files.
    pub scan_skipped: bool,
    /// Escopo: `owner` | `people` | `organization` | `tenant`.
    pub scope: ArchiveScope,
    /// Tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Estado: `pending_scan` | `ready` | `quarantined` | `scan_failed` |
    /// `failed` | `denied`. Só `ready` é servível: todos os demais bloqueiam download e
    /// link público (pipeline de segurança de arquivos).
    ///
    /// `quarantined` × `scan_failed`: no primeiro o motor examinou e reprovou o
    /// conteúdo; no segundo não houve veredito (motor indisponível) e o arquivo
    /// fica bloqueado por precaução - a diferença muda o que dizer ao usuário.
    /// `denied`: negado por tentativa de DoS, com o conteúdo apagado.
    pub status: ArchiveFileStatus,
    /// Quando a recuperação foi pedida (RFC 3339; `null` = nenhum pedido aberto).
    pub thaw_requested_at: Option<DateTime<Utc>>,
    /// Visibilidade: `public` | `private`.
    pub visibility: ArchiveVisibility,
}

/// Uma linha do registro de arquivos apagados de vez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FilePurgeDto {
    /// Content-type.
    pub content_type: String,
    /// Criação do arquivo (RFC 3339).
    pub file_created_at: DateTime<Utc>,
    /// Id que o arquivo tinha.
    pub file_id: String,
    /// Gerenciado pelo sistema.
    pub managed: bool,
    /// Tipo gerenciado (vazio = comum).
    pub managed_kind: String,
    /// Entidade de origem, em texto decimal (`"0"` = nenhuma).
    pub managed_ref_id: String,
    /// Nome.
    pub name: String,
    /// Organização dona.
    pub organization_id: String,
    /// Dono.
    pub owner_user_id: String,
    /// Quando foi apagado de vez (RFC 3339).
    pub purged_at: DateTime<Utc>,
    /// Quem apagou (vazio na retenção; `1` = sistema).
    pub purged_by_user_id: String,
    /// `manual` (uma pessoa, pela lixeira, antes do prazo) | `system` (um
    /// serviço pediu) | `retention` (venceu o prazo da lixeira) |
    /// `quarantine` (bloqueado pela varredura e não liberado no prazo) |
    /// `cache` (cópia de cache vencida ou trocada, sem Lixeira).
    pub reason: ArchivePurgeReason,
    /// Tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Quando foi para a lixeira (RFC 3339).
    pub trashed_at: DateTime<Utc>,
    /// Quem mandou para a lixeira (vazio = não se sabe; `1` = sistema).
    pub trashed_by_user_id: String,
}

/// Página do registro de purgas + cursor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FilePurgesListDto {
    /// Linhas desta página, a mais recente primeiro.
    pub items: Vec<FilePurgeDto>,
    /// Cursor opaco da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for FilePurgesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FilePurgesListDto {
    type Item = FilePurgeDto;
    fn into_items(self) -> Vec<FilePurgeDto> {
        self.items
    }
}

/// Lista de arquivos + cursor de paginação (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FilesListDto {
    /// Arquivos desta página.
    pub items: Vec<FileDto>,
    /// Cursor **opaco** da próxima página (vazio = última página). O cliente
    /// devolve este valor em `page_token` para buscar a página seguinte - nunca
    /// o decodifica nem o monta.
    pub next_page_token: String,
}

impl crate::Page for FilesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FilesListDto {
    type Item = FileDto;
    fn into_items(self) -> Vec<FileDto> {
        self.items
    }
}

/// Pasta do cofre (hierarquia - Fase C).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FolderDto {
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Arquivos que quem pede vê na pasta e nas subpastas.
    #[serde(with = "crate::wire::exact")]
    pub files: i64,
    /// Snowflake da pasta.
    pub id: String,
    /// Gerenciada pelo sistema (não-deletável por usuário comum).
    pub managed: bool,
    /// Nome da pasta.
    pub name: String,
    /// Pasta-mãe (vazio = raiz do cofre).
    pub parent_id: String,
    /// Bytes que quem pede vê na pasta e nas subpastas, lixeira fora. Só a listagem preenche; a criação devolve 0.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

/// Lista de pastas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoldersListDto {
    /// Pastas.
    pub items: Vec<FolderDto>,
}

/// Corpo de concessão de exceção (grant) a uma org ou pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GrantBody {
    /// Organização (quando `subject_type=organization`). Tem de ser a da
    /// requisição, senão 404 com `code = organization_not_allowed`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// `organization` | `person`.
    pub subject_type: GrantSubjectInput,
    /// Usuário (`user_id`, quando `subject_type=person`): quem faz login. O id
    /// do cadastro de pessoas não serve: a concessão era gravada com
    /// ele, o cofre comparava com o usuário da sessão e nada casava.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub user_id: Nullable<String>,
}

impl GrantBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(subject_type: GrantSubjectInput) -> Self {
        Self {
            subject_type,
            organization_id: Nullable::Absent,
            user_id: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `user_id`.
    #[must_use]
    #[inline]
    pub fn user_id(mut self, user_id: impl Into<Nullable<String>>) -> Self {
        self.user_id = user_id.into();
        self
    }
}

/// Concessão de exceção (grant) de um arquivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GrantDto {
    /// Snowflake do grant.
    pub id: String,
    /// Organização (vazio se `subject_type=person`).
    pub organization_id: String,
    /// Permissão concedida (`view`).
    pub permission: ArchivePermission,
    /// `organization` | `person`.
    pub subject_type: ArchiveGrantSubject,
    /// Usuário concedido (vazio se `subject_type=organization`).
    pub user_id: String,
}

string_enum! {
    /// Sujeito de uma concessão de exceção.
    pub enum GrantSubjectInput {
        Organization = "organization",
        Person = "person",
    }
}

/// Lista de grants (`{ items }`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GrantsListDto {
    /// As concessões de exceção em vigor no arquivo.
    pub items: Vec<GrantDto>,
}

/// Corpo de movimentação de arquivo entre pastas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MoveFileBody {
    /// Pasta destino. Obrigatório: `""` move para a raiz do cofre. Era
    /// opcional, e `{}` movia para a raiz sem erro; agora a raiz
    /// é pedida de forma explícita.
    pub folder_id: String,
}

impl MoveFileBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(folder_id: impl Into<String>) -> Self {
        Self {
            folder_id: folder_id.into(),
        }
    }
}

/// Uma decisão humana sobre uma quarentena.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuarantineReviewDto {
    /// Checksum do **conteúdo** revisado: a decisão vale para estes bytes.
    pub checksum_sha256: String,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// `release` (voltou a servir) | `uphold` (bloqueio confirmado).
    pub decision: ArchiveReviewDecision,
    /// Arquivo revisado.
    pub file_id: String,
    /// Snowflake da revisão.
    pub id: String,
    /// Veredito vigente quando o humano decidiu: `clean` | `suspicious` | `malicious`.
    pub overridden_verdict: ArchiveScanVerdict,
    /// Justificativa (obrigatória).
    pub reason: String,
    /// Quem decidiu.
    pub reviewer_user_id: String,
}

/// Página do histórico de revisões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuarantineReviewsListDto {
    /// Revisões, mais recente primeiro.
    pub items: Vec<QuarantineReviewDto>,
    /// Cursor opaco da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for QuarantineReviewsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for QuarantineReviewsListDto {
    type Item = QuarantineReviewDto;
    fn into_items(self) -> Vec<QuarantineReviewDto> {
        self.items
    }
}

/// Corpo de renomeação de pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RenameFolderBody {
    /// Novo nome da pasta (até 255 caracteres, conferidos pelo `archive`).
    pub name: String,
}

impl RenameFolderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// Corpo da decisão de revisão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReviewQuarantineBody {
    /// `release` = falso-positivo, o arquivo volta a ser servível ·
    /// `uphold` = bloqueio confirmado (registrado, para a fila não reapresentar
    /// eternamente o que já foi analisado).
    pub decision: ArchiveReviewDecisionInput,
    /// Por que. **Obrigatório nos dois casos** - liberação sem justificativa é
    /// bypass de segurança sem dono, e ninguém audita depois. Até 1000
    /// caracteres, conferidos pelo `archive`.
    pub reason: String,
}

impl ReviewQuarantineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(decision: ArchiveReviewDecisionInput, reason: impl Into<String>) -> Self {
        Self {
            decision,
            reason: reason.into(),
        }
    }
}

/// Corpo de criação de link de compartilhamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ShareLinkBody {
    /// Expiração (RFC 3339, ex.: `2026-10-25T14:00:00Z`; vazio/ausente = sem expiração).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expires_at: Nullable<DateTime<Utc>>,
    /// `public` (anônimo, o padrão quando ausente) | `self` (autenticado).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub kind: Nullable<ShareLinkKindInput>,
}

impl ShareLinkBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            expires_at: Nullable::Absent,
            kind: Nullable::Absent,
        }
    }

    /// Preenche `expires_at`.
    #[must_use]
    #[inline]
    pub fn expires_at(mut self, expires_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.expires_at = expires_at.into();
        self
    }

    /// Preenche `kind`.
    #[must_use]
    #[inline]
    pub fn kind(mut self, kind: impl Into<Nullable<ShareLinkKindInput>>) -> Self {
        self.kind = kind.into();
        self
    }
}

/// Link de compartilhamento criado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShareLinkDto {
    /// Expiração (RFC 3339; `null` = sem expiração).
    pub expires_at: Option<DateTime<Utc>>,
    /// Snowflake do link.
    pub id: String,
    /// `public` | `self`.
    pub kind: ArchiveShareLinkKind,
    /// Token opaco (compõe a URL pública).
    pub token: Secret,
}

string_enum! {
    /// Tipo do link de compartilhamento pedido.
    pub enum ShareLinkKindInput {
        Public = "public",
        SelfValue = "self",
    }
}

/// Lista de links de compartilhamento (`{ items }`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShareLinksListDto {
    /// Os links de compartilhamento ativos do arquivo.
    pub items: Vec<ShareLinkDto>,
}

/// Corpo da abertura do envio em partes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StartChunkedUploadBody {
    /// Tipo do arquivo (vazio = `application/octet-stream`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub content_type: Nullable<String>,
    /// Pasta destino (ausente = raiz do cofre).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub folder_id: Nullable<String>,
    /// Nome do arquivo (ate 255 caracteres, conferido pelo `archive`).
    pub name: String,
    /// `organization` (padrao) | `tenant` | `people` | `owner`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<String>,
    /// Tamanho total em bytes. Acima do teto do envio em partes: `400`
    /// com `code = file_too_large`.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// `private` (padrao) ou `public`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub visibility: Nullable<String>,
}

impl StartChunkedUploadBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, size_bytes: i64) -> Self {
        Self {
            name: name.into(),
            size_bytes,
            content_type: Nullable::Absent,
            folder_id: Nullable::Absent,
            scope: Nullable::Absent,
            visibility: Nullable::Absent,
        }
    }

    /// Preenche `content_type`.
    #[must_use]
    #[inline]
    pub fn content_type(mut self, content_type: impl Into<Nullable<String>>) -> Self {
        self.content_type = content_type.into();
        self
    }

    /// Preenche `folder_id`.
    #[must_use]
    #[inline]
    pub fn folder_id(mut self, folder_id: impl Into<Nullable<String>>) -> Self {
        self.folder_id = folder_id.into();
        self
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<String>>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Preenche `visibility`.
    #[must_use]
    #[inline]
    pub fn visibility(mut self, visibility: impl Into<Nullable<String>>) -> Self {
        self.visibility = visibility.into();
        self
    }
}

/// A política de guarda da organização da sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoragePoliciesDto {
    /// Todos os escopos, na ordem da tela.
    pub policies: Vec<StoragePolicyDto>,
    /// As últimas 50 mudanças, a mais recente primeiro.
    pub recent_changes: Vec<StoragePolicyChangeDto>,
}

/// Corpo de `PUT /v1/archive/policies`: um escopo por vez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoragePolicyBody {
    /// Só conta o que mudaria, sem gravar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Escopo a gravar.
    pub scope: String,
    /// Os três prazos.
    pub values: StoragePolicyValuesDto,
}

impl StoragePolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(scope: impl Into<String>, values: StoragePolicyValuesDto) -> Self {
        Self {
            scope: scope.into(),
            values,
            dry_run: None,
        }
    }

    /// Preenche `dry_run`.
    #[must_use]
    #[inline]
    pub fn dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = Some(dry_run);
        self
    }
}

/// Uma gravação da política, guardada para sempre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoragePolicyChangeDto {
    /// Os prazos gravados.
    pub after: StoragePolicyValuesDto,
    /// Os prazos de antes (nulo = valia o padrão).
    pub before: Option<StoragePolicyValuesDto>,
    /// Quando (RFC 3339).
    pub changed_at: DateTime<Utc>,
    /// Quem gravou.
    pub changed_by_user_id: String,
    /// Escopo.
    pub scope: String,
}

/// Um escopo da política: faixas, padrão e o valor que vale hoje.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoragePolicyDto {
    /// O padrão do escopo.
    pub defaults: StoragePolicyValuesDto,
    /// Faixa do "congelar após".
    pub freeze_max_months: i32,
    /// Faixa do "congelar após".
    pub freeze_min_months: i32,
    /// Maior guarda em dias (só no escopo `cache`; `0` nos outros).
    pub retention_max_days: i32,
    /// Maior guarda em meses (`0` no escopo `regular`); acima, só "para sempre".
    pub retention_max_months: i32,
    /// Menor guarda em dias (só no escopo `cache`; `0` nos outros).
    pub retention_min_days: i32,
    /// Menor guarda aceita (`0` no escopo `regular`).
    pub retention_min_months: i32,
    /// `regular` (arquivos comuns) ou a chave do módulo (`fiscal`, `pay`...).
    pub scope: String,
    /// Faixa da Lixeira.
    pub trash_max_days: i32,
    /// Faixa da Lixeira.
    pub trash_min_days: i32,
    /// Quando (RFC 3339; `null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
    /// Quem gravou por último (vazio = nunca escolhido, vale o padrão).
    pub updated_by_user_id: String,
    /// O que vale: o escolhido ou, sem escolha, o padrão.
    pub values: StoragePolicyValuesDto,
}

/// Os três prazos de um escopo da política de guarda. Guarda:
/// no escopo `regular` não existe (`retention_months` nulo e
/// `retention_forever` falso); num módulo, ou meses ou "para sempre"; no
/// escopo `cache`, só `retention_days`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoragePolicyValuesDto {
    /// Congelar após, em meses.
    pub freeze_after_months: i32,
    /// Guarda em dias, só no escopo `cache`: a cópia vence N dias depois da
    /// gravação e sai de vez, sem Lixeira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub retention_days: Nullable<i32>,
    /// Guarda "para sempre".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention_forever: Option<bool>,
    /// Guarda em meses, contada da criação do arquivo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub retention_months: Nullable<i32>,
    /// Dias na Lixeira antes de sumir sozinho.
    pub trash_days: i32,
}

impl StoragePolicyValuesDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(freeze_after_months: i32, trash_days: i32) -> Self {
        Self {
            freeze_after_months,
            trash_days,
            retention_days: Nullable::Absent,
            retention_forever: None,
            retention_months: Nullable::Absent,
        }
    }

    /// Preenche `retention_days`.
    #[must_use]
    #[inline]
    pub fn retention_days(mut self, retention_days: impl Into<Nullable<i32>>) -> Self {
        self.retention_days = retention_days.into();
        self
    }

    /// Preenche `retention_forever`.
    #[must_use]
    #[inline]
    pub fn retention_forever(mut self, retention_forever: bool) -> Self {
        self.retention_forever = Some(retention_forever);
        self
    }

    /// Preenche `retention_months`.
    #[must_use]
    #[inline]
    pub fn retention_months(mut self, retention_months: impl Into<Nullable<i32>>) -> Self {
        self.retention_months = retention_months.into();
        self
    }
}

/// Resposta da gravação (ou da prévia) de um escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoragePolicyWriteDto {
    /// A linha do histórico (nula no `dry_run`).
    pub change: Option<StoragePolicyChangeDto>,
    /// Arquivos que a Lixeira nova apagaria de vez.
    #[serde(with = "crate::wire::exact")]
    pub to_purge: i64,
    /// Gerenciados vivos que a guarda nova mandaria para a Lixeira.
    #[serde(with = "crate::wire::exact")]
    pub to_trash: i64,
}

/// Uso do espaço da organização da sessão, por categoria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UsageByCategoryDto {
    /// As categorias com algum arquivo, a que ocupa mais primeiro.
    pub categories: Vec<CategoryUsageDto>,
}

/// Metadados do cofre do tenant (quota + estado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultDto {
    /// Snowflake do cofre.
    pub id: String,
    /// Quota em bytes (`0` = sem limite).
    #[serde(with = "crate::wire::exact")]
    pub quota_bytes: i64,
    /// Estado do cofre: `active` | `suspended`.
    pub status: ArchiveVaultStatus,
}

/// Espaço ocupado pelos arquivos dos cofres de segredos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultFilesUsageDto {
    /// Tamanho lógico somado, em bytes.
    #[serde(with = "crate::wire::exact")]
    pub bytes: i64,
    /// Quantidade de arquivos.
    #[serde(with = "crate::wire::exact")]
    pub files: i64,
}
