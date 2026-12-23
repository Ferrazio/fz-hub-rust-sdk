//! Tipos do módulo `notify`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Secret, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Contador do sininho.
///
/// É o mesmo par que viaja nos headers `X-Fz-Notify-Unread` / `X-Fz-Notify-Seq`
/// de qualquer resposta autenticada - esta rota é o **fallback**
/// para quem não tem uma requisição em que pegar carona.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BadgeDto {
    /// Sequência monotônica do estado. O cliente descarta resposta com `seq`
    /// menor que o último visto - sem isso, duas respostas em voo podem chegar
    /// fora de ordem e o contador **anda para trás** na tela.
    #[serde(with = "crate::wire::exact")]
    pub seq: i64,
    /// Não-lidas dentro da janela visível de 7 dias.
    pub unread: i32,
}

/// Página do inbox + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InboxPageDto {
    /// Itens desta página, do mais recente para o mais antigo.
    pub items: Vec<NotificationItemDto>,
    /// Cursor **opaco** da próxima página (vazio = última). O cliente devolve
    /// este valor em `page_token`; nunca o decodifica nem o monta.
    pub next_page_token: String,
}

impl crate::Page for InboxPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for InboxPageDto {
    type Item = NotificationItemDto;
    fn into_items(self) -> Vec<NotificationItemDto> {
        self.items
    }
}

/// Resposta das mutações de item (`read` / `archive`): o badge já atualizado.
///
/// Devolver o contador junto evita o round-trip que o cliente faria em
/// seguida - e evita a janela em que a tela mostra item lido com badge velho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MutationResultDto {
    /// Contador depois da mutação.
    pub badge: BadgeDto,
}

/// Um item do inbox.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NotificationItemDto {
    /// Criação (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Quantos fatos este item agrupa (`1` = item simples).
    pub group_count: i32,
    /// Id do item (snowflake, como string - `u64` não sobrevive ao JSON de
    /// cliente JS sem perda de precisão).
    pub id: String,
    /// Se veio de um comunicado do operador (fan-out on read).
    pub is_broadcast: bool,
    /// Tipo da notificação (`payable.due_soon`, `certificate.expiring`, …).
    /// O front escolhe o template de texto por este campo.
    pub kind: String,
    /// Parâmetros **estruturados** para o front renderizar no idioma do
    /// usuário. `null` se o `params_json` gravado for ilegível.
    pub params: Map<String, Value>,
    /// Se o usuário já abriu este item. ⚠️ `read` ≠ `seen`: ver §3.
    pub read: bool,
    /// Id do recurso citado; vazio se nenhum.
    pub resource_id: String,
    /// Domínio do recurso citado (`payable`, `certificate`, …); vazio se nenhum.
    pub resource_kind: String,
    /// `info` | `warning` | `critical`.
    pub severity: NotifySeverity,
}

string_enum! {
    /// Gravidade do item do inbox: só documenta os valores, o fio é texto.
    pub enum NotifySeverity {
        Info = "info",
        Warning = "warning",
        Critical = "critical",
    }
}

/// Preferência de silenciamento de UM tipo de evento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreferenceDto {
    /// `event_type` BASE do catálogo (sem sufixo de canal).
    pub event_type: String,
    /// `true` = silenciado. **Opt-out**: o default é receber.
    pub muted: bool,
}

/// Documento de preferências do usuário.
///
/// Traz um item por tipo de evento que **esta pessoa já recebeu** no sininho,
/// mais o que ela já silenciou - não o catálogo inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreferencesDto {
    /// Um item por tipo de evento já recebido ou já silenciado, em ordem
    /// estável.
    pub items: Vec<PreferenceDto>,
}

string_enum! {
    /// Idioma do texto do push.
    pub enum PushLocale {
        PtBr = "pt-BR",
        EnUs = "en-US",
    }
}

string_enum! {
    /// Sistema do aparelho.
    pub enum PushPlatform {
        Android = "android",
        Ios = "ios",
        Windows = "windows",
        Macos = "macos",
    }
}

string_enum! {
    /// Serviço de push do sistema. Cada sistema tem um só: `android` com `fcm`,
    /// `ios` e `macos` com `apns`, `windows` com `wns`.
    pub enum PushProvider {
        Fcm = "fcm",
        Apns = "apns",
        Wns = "wns",
    }
}

/// Body de `PUT /v1/notify/push-devices`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterPushDeviceBody {
    /// Marca do app (`[a-z0-9-]`, até 40). Marca sem credencial de push neste
    /// deploy responde `412`.
    pub brand: String,
    /// Idioma em que o texto do push é escrito.
    pub locale: PushLocale,
    /// Sistema do aparelho.
    pub platform: PushPlatform,
    /// Provedor, o do sistema.
    pub provider: PushProvider,
    /// Token do provedor. No WNS, a URI do canal (`https` num host
    /// `*.notify.windows.com`).
    pub token: Secret,
}

impl RegisterPushDeviceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        brand: impl Into<String>,
        locale: PushLocale,
        platform: PushPlatform,
        provider: PushProvider,
        token: impl Into<Secret>,
    ) -> Self {
        Self {
            brand: brand.into(),
            locale,
            platform,
            provider,
            token: token.into(),
        }
    }
}

/// Corpo do `PUT` de preferência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetPreferenceBody {
    /// `true` silencia; `false` reativa.
    pub muted: bool,
}

impl SetPreferenceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(muted: bool) -> Self {
        Self { muted }
    }
}
