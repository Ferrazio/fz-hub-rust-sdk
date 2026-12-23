//! Tipos do módulo `vault`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

string_enum! {
    /// Quem enxerga o cofre.
    pub enum VaultAudience {
        Members = "members",
        Everyone = "everyone",
    }
}

/// Uma autorização de ferramenta (`consumer_id = "*"`: todos da ferramenta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultAuthorization {
    /// O consumidor, ou `*`.
    pub consumer_id: String,
    /// O nome do consumidor na hora.
    pub consumer_name: String,
    /// Quando.
    pub granted_at: DateTime<Utc>,
    /// Quem autorizou.
    pub granted_by: String,
    /// `flow`, `hooks`, `mailer`, `fiscal`, `etl` ou `iam`.
    pub tool: VaultTool,
}

/// Autoriza uma ferramenta a usar o cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultAuthorizeBody {
    /// O consumidor (id do fluxo, do webhook), ou `*` para todos da
    /// ferramenta. Até 128 caracteres.
    pub consumer_id: String,
    /// O nome do consumidor na hora, para a tela. Até 200 caracteres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consumer_name: Option<String>,
    /// A ferramenta.
    pub tool: VaultTool,
}

impl VaultAuthorizeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(consumer_id: impl Into<String>, tool: VaultTool) -> Self {
        Self {
            consumer_id: consumer_id.into(),
            tool,
            consumer_name: None,
        }
    }

    /// Preenche `consumer_name`.
    #[must_use]
    #[inline]
    pub fn consumer_name(mut self, consumer_name: impl Into<String>) -> Self {
        self.consumer_name = Some(consumer_name.into());
        self
    }
}

/// O que se sabe do certificado guardado, lido na subida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultCertificate {
    /// O emissor.
    pub issuer: String,
    /// Fim da validade (RFC 3339).
    pub not_after: DateTime<Utc>,
    /// Começo da validade (RFC 3339).
    pub not_before: DateTime<Utc>,
    /// O número de série.
    pub serial: String,
    /// O titular (`CN=..`).
    pub subject: String,
    /// SHA-256 do certificado, em hexadecimal.
    pub thumbprint_sha256: String,
}

/// Um cofre novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultCreateBody {
    /// Quem enxerga. Ausente: o padrão do serviço.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub audience: Nullable<VaultAudience>,
    /// Para que serve. Até 500 caracteres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `secrets` ou `files`. Não muda depois.
    pub kind: VaultKind,
    /// O nome, único no escopo (é o que aparece em `{{ vars.<cofre>.X }}`):
    /// 2 a 64 letras, dígitos ou `_`, começando por letra.
    pub name: String,
    /// `tenant` (pede `vault.tenant.manage`) ou `organization`.
    pub scope: VaultScope,
}

impl VaultCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: VaultKind, name: impl Into<String>, scope: VaultScope) -> Self {
        Self {
            kind,
            name: name.into(),
            scope,
            audience: Nullable::Absent,
            description: None,
        }
    }

    /// Preenche `audience`.
    #[must_use]
    #[inline]
    pub fn audience(mut self, audience: impl Into<Nullable<VaultAudience>>) -> Self {
        self.audience = audience.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Um cofre aberto, com o que ele guarda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultDetail {
    /// As autorizações de ferramenta.
    pub authorizations: Vec<VaultAuthorization>,
    /// Os arquivos (cofre de arquivos).
    pub files: Vec<VaultFile>,
    /// As pessoas.
    pub members: Vec<VaultMember>,
    /// Quem usa o cofre.
    pub used_by: Vec<VaultUsedBy>,
    /// Os valores (cofre de segredos).
    pub values: Vec<VaultValue>,
    /// O cofre.
    pub vault: VaultSummary,
}

/// Um arquivo seguro. Nenhuma rota devolve os bytes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultFile {
    /// O certificado lido; `null` quando não é certificado.
    pub certificate: Option<VaultCertificate>,
    /// O tipo MIME.
    pub content_type: String,
    /// O nome original.
    pub file_name: String,
    /// `certificate`, `private_key`, `public_key` ou `other`.
    pub file_type: VaultFileType,
    /// Tem senha guardada.
    pub has_password: bool,
    /// Id (Snowflake).
    pub id: String,
    /// O nome no cofre.
    pub name: String,
    /// SHA-256 do arquivo, em hexadecimal.
    pub sha256: String,
    /// Tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Quando mexeu por último.
    pub updated_at: DateTime<Utc>,
    /// Quem mexeu por último.
    pub updated_by: String,
    /// O cofre.
    pub vault_id: String,
    /// O nome do cofre.
    pub vault_name: String,
    /// A versão (sobe a cada troca).
    pub version: i32,
}

/// O resultado de conferir um arquivo antes de guardar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultFileCheck {
    /// O certificado lido (o de dentro do PKCS#12, quando for).
    pub certificate: Option<VaultCertificate>,
    /// Certificados de cadeia que vieram no PKCS#12.
    pub chain: i32,
    /// O que o conteúdo é: `certificate`, `private_key`, `public_key` ou
    /// `unknown`.
    pub detected: VaultFileDetected,
    /// A chave lida (a privada, no PKCS#12).
    pub key: Option<VaultKeyInfo>,
    /// SHA-256 do arquivo, em hexadecimal.
    pub sha256: String,
    /// Tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Avisos, nenhum impede guardar: `certificate_expired`,
    /// `certificate_not_yet_valid`, `certificate_expires_soon`,
    /// `pkcs12_without_private_key`, `private_key_mismatch`,
    /// `password_not_needed`, `type_mismatch` e `not_recognized`.
    pub warnings: Vec<String>,
}

/// Um arquivo para conferir antes de guardar. Nada é guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultFileCheckBody {
    /// O arquivo em base64 padrão (RFC 4648, com padding). Até 1 MiB depois de
    /// decodificado.
    pub content_base64: String,
    /// O tipo MIME, até 127 caracteres.
    pub content_type: String,
    /// O nome original (`empresa.pfx`): `.pfx`/`.p12` é lido como PKCS#12.
    /// Até 255 caracteres.
    pub file_name: String,
    /// O tipo escolhido: o resultado aponta se o conteúdo é outro.
    pub file_type: VaultFileType,
    /// A senha do PKCS#12 ou da chave privada cifrada, até 256 bytes. Não
    /// fica guardada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub password: Nullable<Secret>,
}

impl VaultFileCheckBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        content_base64: impl Into<String>,
        content_type: impl Into<String>,
        file_name: impl Into<String>,
        file_type: VaultFileType,
    ) -> Self {
        Self {
            content_base64: content_base64.into(),
            content_type: content_type.into(),
            file_name: file_name.into(),
            file_type,
            password: Nullable::Absent,
        }
    }

    /// Preenche `password`.
    #[must_use]
    #[inline]
    pub fn password(mut self, password: impl Into<Nullable<Secret>>) -> Self {
        self.password = password.into();
        self
    }
}

string_enum! {
    /// O que o conteúdo de um arquivo é: só documenta os valores, o
    /// fio é texto.
    pub enum VaultFileDetected {
        Certificate = "certificate",
        PrivateKey = "private_key",
        PublicKey = "public_key",
        Unknown = "unknown",
    }
}

/// A versão nova de um arquivo seguro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultFileReplaceBody {
    /// O arquivo em base64 padrão (RFC 4648, com padding). Até 1 MiB depois de
    /// decodificado.
    pub content_base64: String,
    /// O tipo MIME, até 127 caracteres. Vazio vira `application/octet-stream`.
    pub content_type: String,
    /// O nome original (`empresa.pfx`), até 255 caracteres.
    pub file_name: String,
    /// A senha do certificado A1, quando houver, até 256 bytes. Vai direto ao
    /// serviço.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub password: Nullable<Secret>,
}

impl VaultFileReplaceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        content_base64: impl Into<String>,
        content_type: impl Into<String>,
        file_name: impl Into<String>,
    ) -> Self {
        Self {
            content_base64: content_base64.into(),
            content_type: content_type.into(),
            file_name: file_name.into(),
            password: Nullable::Absent,
        }
    }

    /// Preenche `password`.
    #[must_use]
    #[inline]
    pub fn password(mut self, password: impl Into<Nullable<Secret>>) -> Self {
        self.password = password.into();
        self
    }
}

string_enum! {
    /// Tipo do arquivo seguro.
    pub enum VaultFileType {
        Certificate = "certificate",
        PrivateKey = "private_key",
        PublicKey = "public_key",
        Other = "other",
    }
}

/// Um arquivo novo num cofre de arquivos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultFileUploadBody {
    /// O arquivo em base64 padrão (RFC 4648, com padding). Até 1 MiB depois de
    /// decodificado.
    pub content_base64: String,
    /// O tipo MIME (`application/x-pkcs12`), até 127 caracteres. Vazio vira
    /// `application/octet-stream`.
    pub content_type: String,
    /// O nome original (`empresa.pfx`), até 255 caracteres.
    pub file_name: String,
    /// O tipo.
    pub file_type: VaultFileType,
    /// O nome no cofre (`a1_matriz`), único no cofre: é o de `{{ files.x }}`.
    /// 2 a 64 minúsculas, dígitos ou `_`, começando por letra.
    pub name: String,
    /// A senha do certificado A1, quando houver, até 256 bytes. Vai direto ao
    /// serviço.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub password: Nullable<Secret>,
}

impl VaultFileUploadBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        content_base64: impl Into<String>,
        content_type: impl Into<String>,
        file_name: impl Into<String>,
        file_type: VaultFileType,
        name: impl Into<String>,
    ) -> Self {
        Self {
            content_base64: content_base64.into(),
            content_type: content_type.into(),
            file_name: file_name.into(),
            file_type,
            name: name.into(),
            password: Nullable::Absent,
        }
    }

    /// Preenche `password`.
    #[must_use]
    #[inline]
    pub fn password(mut self, password: impl Into<Nullable<Secret>>) -> Self {
        self.password = password.into();
        self
    }
}

/// Página da pasta "Cofre" do Files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultFilesPage {
    /// Os arquivos.
    pub files: Vec<VaultFile>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for VaultFilesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for VaultFilesPage {
    type Item = VaultFile;
    fn into_items(self) -> Vec<VaultFile> {
        self.files
    }
}

/// O que uma chave é. Nada aqui é segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultKeyInfo {
    /// `RSA`, `EC`, `Ed25519`, `Ed448` ou `DSA`.
    pub algorithm: String,
    /// Tamanho em bits.
    pub bits: i32,
    /// A chave privada veio cifrada no arquivo.
    pub encrypted: bool,
}

string_enum! {
    /// O que o cofre guarda.
    pub enum VaultKind {
        Secrets = "secrets",
        Files = "files",
    }
}

/// Uma pessoa do cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultMember {
    /// Quando.
    pub granted_at: DateTime<Utc>,
    /// Quem deu o papel.
    pub granted_by: String,
    /// `reader`, `user` ou `admin`.
    pub role: VaultRole,
    /// O usuário.
    pub user_id: String,
}

/// O papel de uma pessoa no cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultMemberSetBody {
    /// `reader`, `user` ou `admin`.
    pub role: VaultRole,
}

impl VaultMemberSetBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(role: VaultRole) -> Self {
        Self { role }
    }
}

string_enum! {
    /// Papel de uma pessoa no cofre.
    pub enum VaultRole {
        Reader = "reader",
        User = "user",
        Admin = "admin",
    }
}

string_enum! {
    /// Onde o cofre vale.
    pub enum VaultScope {
        Tenant = "tenant",
        Organization = "organization",
    }
}

/// Um cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultSummary {
    /// `members` ou `everyone`.
    pub audience: VaultAudience,
    /// Quando criou.
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by: String,
    /// A descrição.
    pub description: String,
    /// Id (Snowflake).
    pub id: String,
    /// Quantos valores ou arquivos guarda.
    pub item_count: i32,
    /// `secrets` ou `files`.
    pub kind: VaultKind,
    /// O papel de quem pergunta: `reader`, `user` ou `admin`.
    pub my_role: VaultRole,
    /// O nome.
    pub name: String,
    /// A organização do cofre; vazio no de tenant.
    pub organization_id: String,
    /// `tenant` ou `organization`.
    pub scope: VaultScope,
    /// Quando mexeu por último.
    pub updated_at: DateTime<Utc>,
    /// Quem mexeu por último.
    pub updated_by: String,
}

string_enum! {
    /// Ferramenta que consome um cofre.
    pub enum VaultTool {
        Flow = "flow",
        Hooks = "hooks",
        Mailer = "mailer",
        Fiscal = "fiscal",
        Etl = "etl",
        Iam = "iam",
    }
}

/// Troca nome, descrição e público de um cofre. Campo ausente fica como
/// está; ao menos um dos três tem de vir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct VaultUpdateBody {
    /// Quem enxerga. Ausente: fica como está.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub audience: Nullable<VaultAudience>,
    /// A descrição nova; vazia apaga. Ausente: fica como está.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// O `updated_at` do cofre lido antes de editar. Com ele, a edição só
    /// grava se ninguém mexeu no cofre depois; senão `409 concurrent_update`.
    /// Ausente: grava sem conferir.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_updated_at: Nullable<DateTime<Utc>>,
    /// O nome novo. Ausente: fica como está.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl VaultUpdateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            audience: Nullable::Absent,
            description: Nullable::Absent,
            expected_updated_at: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `audience`.
    #[must_use]
    #[inline]
    pub fn audience(mut self, audience: impl Into<Nullable<VaultAudience>>) -> Self {
        self.audience = audience.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `expected_updated_at`.
    #[must_use]
    #[inline]
    pub fn expected_updated_at(
        mut self,
        expected_updated_at: impl Into<Nullable<DateTime<Utc>>>,
    ) -> Self {
        self.expected_updated_at = expected_updated_at.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// Quem usa o cofre. `authorized = false` é um pedido esperando o admin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultUsedBy {
    /// Já autorizado pelo admin do cofre.
    pub authorized: bool,
    /// O id do consumidor.
    pub id: String,
    /// O tipo do consumidor (`flow`, `hooks_destination`).
    pub kind: String,
    /// O nome do consumidor.
    pub name: String,
    /// A ferramenta: o texto de `kind` antes do primeiro `_` (o cofre só
    /// registra consumidor de ferramenta conhecida).
    pub tool: VaultTool,
}

/// Um valor de um cofre de segredos. No fechado, `value` vem sempre vazio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultValue {
    /// Id (Snowflake).
    pub id: String,
    /// `variable` ou `secret`.
    pub kind: VaultValueKind,
    /// Só no aberto: o texto tem cara de credencial e convém selar.
    pub looks_like_credential: bool,
    /// O nome.
    pub name: String,
    /// Quando mexeu por último.
    pub updated_at: DateTime<Utc>,
    /// Quem mexeu por último.
    pub updated_by: String,
    /// O valor aberto; vazio no fechado.
    pub value: String,
    /// O cofre.
    pub vault_id: String,
    /// A versão do segredo (1 na criação, sobe a cada rotação). Variável não
    /// tem versão: vem sempre 0, e a mudança se vê por `updated_at`.
    pub version: i32,
}

/// Um valor novo num cofre de segredos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultValueCreateBody {
    /// `variable` (aberto) ou `secret` (fechado).
    pub kind: VaultValueKind,
    /// O nome (`API_TOKEN`), único no cofre: 2 a 64 maiúsculas, dígitos ou
    /// `_`, começando por letra.
    pub name: String,
    /// O valor, em bytes UTF-8: variável até 8 KiB; segredo de 1 byte a
    /// 16 KiB.
    pub value: String,
}

impl VaultValueCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: VaultValueKind, name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            value: value.into(),
        }
    }
}

string_enum! {
    /// Valor aberto ou fechado.
    pub enum VaultValueKind {
        Variable = "variable",
        Secret = "secret",
    }
}

/// O valor novo de um segredo (rotação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultValueRotateBody {
    /// A versão do segredo lida antes de rotacionar. Com ela, repetir a mesma
    /// rotação (clique duplo, nova tentativa) dá `409 concurrent_rotation` em
    /// vez de gravar outra versão igual. Ausente: grava sem conferir.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_version: Nullable<i32>,
    /// O segredo novo, de 1 byte a 16 KiB em UTF-8.
    pub value: String,
}

impl VaultValueRotateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            expected_version: Nullable::Absent,
        }
    }

    /// Preenche `expected_version`.
    #[must_use]
    #[inline]
    pub fn expected_version(mut self, expected_version: impl Into<Nullable<i32>>) -> Self {
        self.expected_version = expected_version.into();
        self
    }
}

/// O valor novo de uma variável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultValueSetBody {
    /// O `updated_at` do valor lido antes de editar. Com ele, a troca só
    /// grava se ninguém mexeu depois; senão `409 concurrent_update`.
    /// Ausente: grava sem conferir.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_updated_at: Nullable<DateTime<Utc>>,
    /// O valor, até 8 KiB em bytes UTF-8.
    pub value: String,
}

impl VaultValueSetBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            expected_updated_at: Nullable::Absent,
        }
    }

    /// Preenche `expected_updated_at`.
    #[must_use]
    #[inline]
    pub fn expected_updated_at(
        mut self,
        expected_updated_at: impl Into<Nullable<DateTime<Utc>>>,
    ) -> Self {
        self.expected_updated_at = expected_updated_at.into();
        self
    }
}

/// Página de cofres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VaultsPage {
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
    /// Os cofres.
    pub vaults: Vec<VaultSummary>,
}

impl crate::Page for VaultsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for VaultsPage {
    type Item = VaultSummary;
    fn into_items(self) -> Vec<VaultSummary> {
        self.vaults
    }
}
