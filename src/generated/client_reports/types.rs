//! Tipos do módulo `clientReports`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Um relatório de falha, já raspado no aparelho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClientReport {
    /// Marca, perfil, versão, plataforma e SDK do build que falhou.
    pub app: ClientReportApp,
    /// Quando aconteceu, ISO 8601 (RFC 3339).
    pub at: DateTime<Utc>,
    /// Quantas vezes o mesmo erro aconteceu na sessão.
    pub count: i32,
    /// `true` quando o app morreu com a falha.
    pub fatal: bool,
    /// Impressão digital do erro (nome, mensagem e primeira linha da pilha):
    /// o mesmo defeito agrupa por ela.
    pub fingerprint: String,
    /// Id do relatório, gerado no aparelho.
    pub id: String,
    /// `crash` ou `error`.
    pub kind: ReportKind,
    /// Mensagem do erro, raspada.
    pub message: String,
    /// Nome do erro (`TypeError`).
    pub name: String,
    /// O `request_id` do último pedido que falhou: o endereço do trace.
    #[serde(
        rename = "requestId",
        default,
        skip_serializing_if = "Nullable::is_absent"
    )]
    pub request_id: Nullable<String>,
    /// Tela em que estava, sem id (`/pay/titles/:id`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub screen: Nullable<String>,
    /// Quem pegou a falha no app.
    pub source: ReportSource,
    /// Linhas da pilha, raspadas, até 30.
    pub stack: Vec<String>,
    /// As últimas migalhas (pedidos, telas, notas), até 30.
    pub trail: Vec<ClientReportCrumb>,
}

impl ClientReport {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: ClientReportRequired) -> Self {
        Self {
            app: required.app,
            at: required.at,
            count: required.count,
            fatal: required.fatal,
            fingerprint: required.fingerprint,
            id: required.id,
            kind: required.kind,
            message: required.message,
            name: required.name,
            source: required.source,
            stack: required.stack,
            trail: required.trail,
            request_id: Nullable::Absent,
            screen: Nullable::Absent,
        }
    }

    /// Preenche `requestId`.
    #[must_use]
    #[inline]
    pub fn request_id(mut self, request_id: impl Into<Nullable<String>>) -> Self {
        self.request_id = request_id.into();
        self
    }

    /// Preenche `screen`.
    #[must_use]
    #[inline]
    pub fn screen(mut self, screen: impl Into<Nullable<String>>) -> Self {
        self.screen = screen.into();
        self
    }
}

/// Campos obrigatórios de [`ClientReport`].
#[derive(Debug, Clone, PartialEq)]
pub struct ClientReportRequired {
    /// Marca, perfil, versão, plataforma e SDK do build que falhou.
    pub app: ClientReportApp,
    /// Quando aconteceu, ISO 8601 (RFC 3339).
    pub at: DateTime<Utc>,
    /// Quantas vezes o mesmo erro aconteceu na sessão.
    pub count: i32,
    /// `true` quando o app morreu com a falha.
    pub fatal: bool,
    /// Impressão digital do erro (nome, mensagem e primeira linha da pilha):
    /// o mesmo defeito agrupa por ela.
    pub fingerprint: String,
    /// Id do relatório, gerado no aparelho.
    pub id: String,
    /// `crash` ou `error`.
    pub kind: ReportKind,
    /// Mensagem do erro, raspada.
    pub message: String,
    /// Nome do erro (`TypeError`).
    pub name: String,
    /// Quem pegou a falha no app.
    pub source: ReportSource,
    /// Linhas da pilha, raspadas, até 30.
    pub stack: Vec<String>,
    /// As últimas migalhas (pedidos, telas, notas), até 30.
    pub trail: Vec<ClientReportCrumb>,
}

/// Quem está chamando: marca, perfil, versão, plataforma e versão do SDK.
/// Nunca a pessoa, o tenant ou a organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClientReportApp {
    /// Id da marca (`brands/<id>`).
    pub brand: String,
    /// Plataforma (`android`, `ios`, `web`, `windows`...).
    pub platform: String,
    /// Perfil do build (`dev`, `prod`).
    pub profile: String,
    /// Versão do `fz-hub-node-sdk` no build.
    pub sdk: String,
    /// Versão do app.
    pub version: String,
}

impl ClientReportApp {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        brand: impl Into<String>,
        platform: impl Into<String>,
        profile: impl Into<String>,
        sdk: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        Self {
            brand: brand.into(),
            platform: platform.into(),
            profile: profile.into(),
            sdk: sdk.into(),
            version: version.into(),
        }
    }
}

/// Uma migalha do rastro. `request` traz método, caminho sem id, status,
/// duração e, quando houver, o `requestId`; `screen` traz o caminho da tela;
/// `note` traz uma frase.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClientReportCrumb {
    /// Milissegundos desde 1970.
    #[serde(with = "crate::wire::exact")]
    pub at: i64,
    /// `request`, `screen` ou `note`.
    pub kind: CrumbKind,
    /// A frase da nota (`note`), raspada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub message: Nullable<String>,
    /// Método HTTP do pedido (`request`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub method: Nullable<CrumbMethod>,
    /// Duração do pedido em milissegundos.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub ms: Nullable<i64>,
    /// Caminho sem id do pedido (`request`) ou da tela (`screen`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub path: Nullable<String>,
    /// O `request_id` da resposta, quando veio.
    #[serde(
        rename = "requestId",
        default,
        skip_serializing_if = "Nullable::is_absent"
    )]
    pub request_id: Nullable<String>,
    /// Status HTTP; `0` quando a rede falhou.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<i32>,
}

impl ClientReportCrumb {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(at: i64, kind: CrumbKind) -> Self {
        Self {
            at,
            kind,
            message: Nullable::Absent,
            method: Nullable::Absent,
            ms: Nullable::Absent,
            path: Nullable::Absent,
            request_id: Nullable::Absent,
            status: Nullable::Absent,
        }
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<Nullable<String>>) -> Self {
        self.message = message.into();
        self
    }

    /// Preenche `method`.
    #[must_use]
    #[inline]
    pub fn method(mut self, method: impl Into<Nullable<CrumbMethod>>) -> Self {
        self.method = method.into();
        self
    }

    /// Preenche `ms`.
    #[must_use]
    #[inline]
    pub fn ms(mut self, ms: impl Into<Nullable<i64>>) -> Self {
        self.ms = ms.into();
        self
    }

    /// Preenche `path`.
    #[must_use]
    #[inline]
    pub fn path(mut self, path: impl Into<Nullable<String>>) -> Self {
        self.path = path.into();
        self
    }

    /// Preenche `requestId`.
    #[must_use]
    #[inline]
    pub fn request_id(mut self, request_id: impl Into<Nullable<String>>) -> Self {
        self.request_id = request_id.into();
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: impl Into<Nullable<i32>>) -> Self {
        self.status = status.into();
        self
    }
}

/// Corpo de `POST /v1/client-reports`: o lote que o app manda de uma vez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClientReportsBody {
    /// De 1 a 10 relatórios (o lote do app).
    pub reports: Vec<ClientReport>,
}

impl ClientReportsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reports: impl IntoIterator<Item = impl Into<ClientReport>>) -> Self {
        Self {
            reports: reports.into_iter().map(Into::into).collect(),
        }
    }
}

string_enum! {
    /// Tipo da migalha do rastro.
    pub enum CrumbKind {
        Request = "request",
        Screen = "screen",
        Note = "note",
    }
}

string_enum! {
    /// Método HTTP de uma migalha `request`.
    pub enum CrumbMethod {
        Get = "GET",
        Post = "POST",
        Put = "PUT",
        Patch = "PATCH",
        Delete = "DELETE",
        Head = "HEAD",
        Options = "OPTIONS",
    }
}

string_enum! {
    /// `crash` quando o app morreu, `error` quando seguiu.
    pub enum ReportKind {
        Crash = "crash",
        Error = "error",
    }
}

string_enum! {
    /// Quem pegou a falha: o tratador global, a fronteira da navegação, a
    /// promessa sem tratamento ou uma chamada explícita.
    pub enum ReportSource {
        Global = "global",
        Boundary = "boundary",
        Promise = "promise",
        Manual = "manual",
    }
}
