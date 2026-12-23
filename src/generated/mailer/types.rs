//! Tipos do módulo `mailer`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Template embutido de um e-mail de acesso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountTemplateDto {
    /// Corpo HTML (Jinja).
    pub html_template: String,
    /// Nome legível.
    pub name: String,
    /// `true` = o escopo da sessão tem um template ativo com esta chave, e é
    /// ele que sai no lugar do embutido.
    pub overridden: bool,
    /// Remetente pelo qual este e-mail sai (`no_reply` nos de acesso, `contact`
    /// no envio ao contador), quando o escopo tem essa chave.
    pub sender_key: String,
    /// Assunto (Jinja).
    pub subject_template: String,
    /// Chave lógica (ex.: `iam_login_invite`).
    pub template_key: String,
    /// Corpo texto puro.
    pub text_template: String,
    /// Variáveis que quem pede o e-mail manda.
    pub variables: Vec<String>,
}

/// Os templates embutidos de acesso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountTemplatesListDto {
    /// Um item por e-mail de acesso.
    pub items: Vec<AccountTemplateDto>,
}

/// Corpo da ativação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ActivateStandardTemplateVersionBody {
    /// Organização (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl ActivateStandardTemplateVersionBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Resultado da ativação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActivateStandardTemplateVersionDto {
    /// Versão ativa agora; `0` = volta o embutido da Ferrazio.
    pub active_version: i32,
    /// Chave padrão.
    pub template_key: String,
}

/// Corpo da inclusão na lista de supressão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddEmailSuppressionBody {
    /// Endereço a suprimir.
    pub email: String,
    /// Motivo (opcional, até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl AddEmailSuppressionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            reason: Nullable::Absent,
        }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<Nullable<String>>) -> Self {
        self.reason = reason.into();
        self
    }
}

/// Corpo de criação de Template. `organization_id` opcional refina o escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateTemplateBody {
    /// O HTML como escrito no editor, quando o enviado (`html_template`) é
    /// ele com o CSS aplicado em cada elemento. Só é guardado para a edição.
    /// Ausente ou vazio = o HTML é o próprio `html_template`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub html_source: Nullable<String>,
    /// Corpo HTML (Jinja), o que é enviado. Teto maior que o do
    /// `html_source`: o CSS aplicado em cada elemento engorda o HTML.
    pub html_template: String,
    /// Nome legível.
    pub name: String,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Remetente que o template pede (`contact`, `no_reply` ou uma chave do
    /// cliente). Ausente = o padrão da chave do template.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sender_key: Nullable<String>,
    /// Assunto (Jinja).
    pub subject_template: String,
    /// Chave lógica (única por tenant/org).
    pub template_key: String,
    /// Corpo texto alternativo (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub text_template: Nullable<String>,
}

impl CreateTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        html_template: impl Into<String>,
        name: impl Into<String>,
        subject_template: impl Into<String>,
        template_key: impl Into<String>,
    ) -> Self {
        Self {
            html_template: html_template.into(),
            name: name.into(),
            subject_template: subject_template.into(),
            template_key: template_key.into(),
            html_source: Nullable::Absent,
            organization_id: Nullable::Absent,
            sender_key: Nullable::Absent,
            text_template: Nullable::Absent,
        }
    }

    /// Preenche `html_source`.
    #[must_use]
    #[inline]
    pub fn html_source(mut self, html_source: impl Into<Nullable<String>>) -> Self {
        self.html_source = html_source.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `sender_key`.
    #[must_use]
    #[inline]
    pub fn sender_key(mut self, sender_key: impl Into<Nullable<String>>) -> Self {
        self.sender_key = sender_key.into();
        self
    }

    /// Preenche `text_template`.
    #[must_use]
    #[inline]
    pub fn text_template(mut self, text_template: impl Into<Nullable<String>>) -> Self {
        self.text_template = text_template.into();
        self
    }
}

/// Resultado de remoção do remetente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteSenderConfigResultDto {
    /// `true` se removido (idempotente: também `true` quando já não havia nada).
    pub deleted: bool,
}

/// Resultado de remoção de template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteTemplateResultDto {
    /// `true` se removido.
    pub deleted: bool,
}

/// Lista paginada do Histórico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeliveriesListDto {
    /// Envios da página atual.
    pub items: Vec<DeliveryDto>,
    /// Cursor da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for DeliveriesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for DeliveriesListDto {
    type Item = DeliveryDto;
    fn into_items(self) -> Vec<DeliveryDto> {
        self.items
    }
}

/// Um envio (linha do Histórico).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeliveryDto {
    /// Momento (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Mensagem de erro (vazio = nenhum).
    pub error: String,
    /// Snowflake.
    pub id: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Receipt do provider (vazio = nenhum).
    pub provider_receipt: String,
    /// Destinatário(s).
    pub recipient: String,
    /// Id devolvido por `POST /v1/mailer/emails` quando o e-mail veio do envio
    /// direto. Vazio nos demais.
    pub send_id: String,
    /// `sent` | `failed`.
    pub status: MailerDeliveryStatus,
    /// Assunto renderizado.
    pub subject: String,
    /// Template usado.
    pub template_key: String,
}

/// Envio aceito e posto na fila.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailQueuedDto {
    /// Id do envio (Snowflake). No histórico (`GET /v1/mailer/deliveries`) ele
    /// volta no campo `send_id` e serve de filtro (`?send_id=<id>`).
    pub id: String,
}

/// Se o envio direto funciona agora para a sessão ou a chave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailReadinessDto {
    /// `true` quando um envio agora seria aceito, salvo destinatário suprimido
    /// ou teto da hora.
    pub ready: bool,
    /// Por que não está pronto, com o mesmo `code` que o envio devolveria
    /// (`sender_not_configured`). `null` quando `ready = true`.
    pub reason: Option<MailerReadinessReason>,
}

/// Um endereço na lista de supressão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailSuppressionDto {
    /// Quando entrou na lista (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Endereço, em minúsculas.
    pub email: String,
    /// Por que entrou na lista (pode ser vazio).
    pub reason: String,
    /// `organization` (só esta organização) ou `tenant` (todas as organizações).
    pub scope: MailerScope,
}

/// Uma página da lista de supressão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailSuppressionsListDto {
    /// Endereços da página, em ordem alfabética.
    pub items: Vec<EmailSuppressionDto>,
    /// Cursor da próxima página. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for EmailSuppressionsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for EmailSuppressionsListDto {
    type Item = EmailSuppressionDto;
    fn into_items(self) -> Vec<EmailSuppressionDto> {
        self.items
    }
}

/// Resultado da consulta de remetente (escopo pode não ter nenhum).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetSenderConfigDto {
    /// Configuração resolvida (`null` quando `found = false`). `found = false`
    /// é o estado em que o disparo desta organização **falha**: nenhum
    /// remetente próprio, e a plataforma não empresta o dela.
    pub config: Option<SenderConfigDto>,
    /// `true` se existe configuração no escopo (org ou tenant).
    pub found: bool,
}

/// Os remetentes que valem para a sessão corrente, um por chave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListSenderConfigsDto {
    /// Em ordem de chave. Cada item diz em `scope` se é da organização
    /// corrente ou herdado do tenant. Vazio = o escopo não tem remetente, e
    /// todo e-mail de negócio falha com `sender_not_configured`.
    pub items: Vec<SenderConfigDto>,
}

string_enum! {
    /// Situação de um envio no Histórico.
    pub enum MailerDeliveryStatus {
        Sent = "sent",
        Failed = "failed",
    }
}

string_enum! {
    /// Região da conta Mailgun.
    pub enum MailerMailgunRegion {
        Us = "us",
        Eu = "eu",
    }
}

string_enum! {
    /// Por que o envio direto não está pronto.
    pub enum MailerReadinessReason {
        SenderNotConfigured = "sender_not_configured",
    }
}

string_enum! {
    /// De qual escopo é a linha: da organização corrente ou herdada do tenant.
    pub enum MailerScope {
        Organization = "organization",
        Tenant = "tenant",
    }
}

string_enum! {
    /// Por onde o remetente sai.
    pub enum MailerSenderProvider {
        Smtp = "smtp",
        Mailgun = "mailgun",
        Stdout = "stdout",
    }
}

string_enum! {
    /// Modo TLS do SMTP. Vazio no remetente Mailgun.
    pub enum MailerSmtpTls {
        Starttls = "starttls",
        Implicit = "implicit",
        Empty = "",
    }
}

string_enum! {
    /// Grupo de uma chave do catálogo padrão, para a tela.
    pub enum MailerStandardCategory {
        Code = "code",
        SecurityAlert = "security_alert",
        Invite = "invite",
        PasswordReset = "password_reset",
    }
}

string_enum! {
    /// Tipo de uma variável no contrato de uma chave padrão: diz onde
    /// o modelo da empresa pode pôr a variável.
    pub enum MailerStandardVariableKind {
        Text = "text",
        Code = "code",
        Link = "link",
        Pixel = "pixel",
    }
}

/// Fragmentos renderizados (resposta de `/preview`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewResultDto {
    /// Corpo HTML renderizado.
    pub html: String,
    /// Assunto renderizado.
    pub subject: String,
    /// Corpo texto renderizado (vazio se não houver `text_template`).
    pub text: String,
    /// Tags (variáveis) usadas no template - o "manual" daquele template.
    pub variables: Vec<String>,
}

/// Corpo de pré-visualização (rascunho ad-hoc, não persiste).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PreviewTemplateBody {
    /// Corpo HTML (Jinja), já com o CSS aplicado quando o editor o
    /// preparou (teto como na criação).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html_template: Option<String>,
    /// Assunto (Jinja).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_template: Option<String>,
    /// Corpo texto alternativo (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_template: Option<String>,
    /// Objeto JSON de variáveis de exemplo (vazio = `{}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variables_json: Option<String>,
}

impl PreviewTemplateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            html_template: None,
            subject_template: None,
            text_template: None,
            variables_json: None,
        }
    }

    /// Preenche `html_template`.
    #[must_use]
    #[inline]
    pub fn html_template(mut self, html_template: impl Into<String>) -> Self {
        self.html_template = Some(html_template.into());
        self
    }

    /// Preenche `subject_template`.
    #[must_use]
    #[inline]
    pub fn subject_template(mut self, subject_template: impl Into<String>) -> Self {
        self.subject_template = Some(subject_template.into());
        self
    }

    /// Preenche `text_template`.
    #[must_use]
    #[inline]
    pub fn text_template(mut self, text_template: impl Into<String>) -> Self {
        self.text_template = Some(text_template.into());
        self
    }

    /// Preenche `variables_json`.
    #[must_use]
    #[inline]
    pub fn variables_json(mut self, variables_json: impl Into<String>) -> Self {
        self.variables_json = Some(variables_json.into());
        self
    }
}

/// Resultado da remoção de um endereço da lista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RemoveEmailSuppressionResultDto {
    /// `false` quando o endereço não estava na lista deste escopo.
    pub removed: bool,
}

/// Corpo de gravação de uma versão nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveStandardTemplateVersionBody {
    /// `true` = a versão já passa a valer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activate: Option<bool>,
    /// HTML como escrito no editor (opcional, só para a edição).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub html_source: Nullable<String>,
    /// HTML (Jinja), o que é enviado.
    pub html_template: String,
    /// Nome legível.
    pub name: String,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Remetente (`contact`, `no_reply` ou uma chave do cliente). Ausente =
    /// o padrão da chave.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sender_key: Nullable<String>,
    /// Assunto (Jinja).
    pub subject_template: String,
    /// Texto alternativo (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub text_template: Nullable<String>,
}

impl SaveStandardTemplateVersionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        html_template: impl Into<String>,
        name: impl Into<String>,
        subject_template: impl Into<String>,
    ) -> Self {
        Self {
            html_template: html_template.into(),
            name: name.into(),
            subject_template: subject_template.into(),
            activate: None,
            html_source: Nullable::Absent,
            organization_id: Nullable::Absent,
            sender_key: Nullable::Absent,
            text_template: Nullable::Absent,
        }
    }

    /// Preenche `activate`.
    #[must_use]
    #[inline]
    pub fn activate(mut self, activate: bool) -> Self {
        self.activate = Some(activate);
        self
    }

    /// Preenche `html_source`.
    #[must_use]
    #[inline]
    pub fn html_source(mut self, html_source: impl Into<Nullable<String>>) -> Self {
        self.html_source = html_source.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `sender_key`.
    #[must_use]
    #[inline]
    pub fn sender_key(mut self, sender_key: impl Into<Nullable<String>>) -> Self {
        self.sender_key = sender_key.into();
        self
    }

    /// Preenche `text_template`.
    #[must_use]
    #[inline]
    pub fn text_template(mut self, text_template: impl Into<Nullable<String>>) -> Self {
        self.text_template = text_template.into();
        self
    }
}

/// Corpo do envio direto: o e-mail já pronto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendEmailBody {
    /// Corpo HTML, já pronto. Não passa por template nenhum.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub html: Nullable<String>,
    /// Chave de idempotência do envio, de 1 a 128 caracteres
    /// ASCII visíveis. O cabeçalho `Idempotency-Key` vale o mesmo, e os dois
    /// juntos têm de ser iguais. A mesma chave com o mesmo pedido, no mesmo
    /// escopo e dentro de 24 horas, devolve o mesmo `id` sem enviar de novo nem
    /// gastar vaga do teto; com outro pedido, `409 idempotency_key_reused`. Sem
    /// chave, cada chamada é um envio novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Endereço do `Reply-To`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_to: Nullable<String>,
    /// Por qual remetente do escopo sair (`contact`, `no_reply` ou uma chave
    /// criada pelo cliente). Ausente = `contact`. Chave sem remetente cai em
    /// `contact` e depois em `no_reply`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sender_key: Nullable<String>,
    /// Assunto, sem quebra de linha.
    pub subject: String,
    /// Corpo em texto puro. Obrigatório: é o que aparece em cliente de e-mail
    /// sem HTML, e é dele que sai o HTML quando `html` não vem.
    pub text: String,
    /// Destinatário (um endereço só).
    pub to: String,
}

impl SendEmailBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(subject: impl Into<String>, text: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            subject: subject.into(),
            text: text.into(),
            to: to.into(),
            html: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            reply_to: Nullable::Absent,
            sender_key: Nullable::Absent,
        }
    }

    /// Preenche `html`.
    #[must_use]
    #[inline]
    pub fn html(mut self, html: impl Into<Nullable<String>>) -> Self {
        self.html = html.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `reply_to`.
    #[must_use]
    #[inline]
    pub fn reply_to(mut self, reply_to: impl Into<Nullable<String>>) -> Self {
        self.reply_to = reply_to.into();
        self
    }

    /// Preenche `sender_key`.
    #[must_use]
    #[inline]
    pub fn sender_key(mut self, sender_key: impl Into<Nullable<String>>) -> Self {
        self.sender_key = sender_key.into();
        self
    }
}

/// Corpo de disparo de teste de um template salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendTestBody {
    /// Organização dona do template (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Destinatários do teste: 1 a 10 endereços válidos. O teste é
    /// para conferir o modelo, não um envio em massa sem chave nem teto.
    pub to: Vec<String>,
    /// Objeto JSON de variáveis para renderizar (vazio = `{}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variables_json: Option<String>,
}

impl SendTestBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(to: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            to: to.into_iter().map(Into::into).collect(),
            organization_id: Nullable::Absent,
            variables_json: None,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `variables_json`.
    #[must_use]
    #[inline]
    pub fn variables_json(mut self, variables_json: impl Into<String>) -> Self {
        self.variables_json = Some(variables_json.into());
        self
    }
}

/// Resultado do enfileiramento de um disparo de teste.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendTestResultDto {
    /// `true` se o disparo foi publicado na fila.
    pub queued: bool,
}

/// Configuração de remetente resolvida para o escopo.
///
/// `provider` diz por onde sai: os campos de SMTP (`host` a `has_password`)
/// valem para `smtp`, os de Mailgun (`mailgun_*`, `has_api_key`) para
/// `mailgun`; os do outro vêm vazios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SenderConfigDto {
    /// Endereço de e-mail do remetente. Nunca é um endereço da Ferrazio - é
    /// sempre o e-mail do próprio tenant/org (regra do produto).
    pub from_email: String,
    /// Nome de exibição do remetente (cabeçalho `From`).
    pub from_name: String,
    /// `true` se há API key do Mailgun gravada. A key nunca é devolvida em texto.
    pub has_api_key: bool,
    /// `true` se há senha gravada. A senha nunca é devolvida em texto.
    pub has_password: bool,
    /// Host SMTP.
    pub host: String,
    /// Domínio de envio verificado na conta Mailgun (ex.: `mg.lojadaana.com.br`).
    pub mailgun_domain: String,
    /// Região da conta Mailgun: `us` (`api.mailgun.net`) ou `eu` (`api.eu.mailgun.net`).
    pub mailgun_region: MailerMailgunRegion,
    /// Porta SMTP.
    pub port: i32,
    /// Por onde o remetente sai: `smtp`, `mailgun` ou `stdout` (só o seed de
    /// desenvolvimento grava este).
    pub provider: MailerSenderProvider,
    /// De onde veio esta configuração: `organization` (a organização corrente
    /// tem SMTP próprio) ou `tenant` (herdado; a org corrente não sobrepôs).
    pub scope: MailerScope,
    /// Qual remetente do escopo é este: `contact`, `no_reply` ou uma chave
    /// criada pelo cliente.
    pub sender_key: String,
    /// `starttls` (porta 587, upgrade) ou `implicit` (porta 465, "smtps"/SSL
    /// desde a conexão). Vazio no remetente Mailgun.
    pub tls: MailerSmtpTls,
    /// Usuário SMTP.
    pub username: String,
}

/// Corpo de configuração (PUT) de um remetente.
///
/// Grava sempre no escopo exato da sessão corrente (organização, se houver
/// uma selecionada; senão tenant) - sem cascata na escrita. Com `provider`
/// `smtp` (ou ausente) valem `host`, `port`, `username`, `password` e `tls`;
/// com `mailgun`, `mailgun_domain`, `mailgun_region` e `api_key`. Os campos
/// do outro provedor são ignorados e a linha os grava vazios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetSenderConfigBody {
    /// API key do Mailgun. **Ausente preserva** a key já gravada neste escopo;
    /// a primeira gravação Mailgun do escopo exige a key.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub api_key: Nullable<Secret>,
    /// Endereço de e-mail do remetente. Deve ser um e-mail próprio do
    /// tenant/org - nunca um endereço da Ferrazio.
    pub from_email: String,
    /// Nome de exibição do remetente (cabeçalho `From`).
    pub from_name: String,
    /// Host SMTP (obrigatório com `smtp`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Domínio de envio verificado na conta Mailgun, ex.: `mg.lojadaana.com.br`
    /// (obrigatório com `mailgun`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mailgun_domain: Option<String>,
    /// Região da conta Mailgun: `us` (padrão) ou `eu`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mailgun_region: Option<String>,
    /// Senha SMTP. **Ausente preserva** a senha já gravada neste escopo;
    /// primeira gravação do escopo exige senha (não há o que preservar).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub password: Nullable<Secret>,
    /// Porta SMTP, 1..=65535 (obrigatória com `smtp`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<i32>,
    /// `smtp` (padrão) ou `mailgun`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// `starttls` (porta 587, upgrade) ou `implicit` (porta 465, "smtps"/SSL
    /// desde a conexão). Obrigatório com `smtp`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls: Option<String>,
    /// Usuário SMTP (obrigatório com `smtp`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

impl SetSenderConfigBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(from_email: impl Into<String>, from_name: impl Into<String>) -> Self {
        Self {
            from_email: from_email.into(),
            from_name: from_name.into(),
            api_key: Nullable::Absent,
            host: None,
            mailgun_domain: None,
            mailgun_region: None,
            password: Nullable::Absent,
            port: None,
            provider: None,
            tls: None,
            username: None,
        }
    }

    /// Preenche `api_key`.
    #[must_use]
    #[inline]
    pub fn api_key(mut self, api_key: impl Into<Nullable<Secret>>) -> Self {
        self.api_key = api_key.into();
        self
    }

    /// Preenche `host`.
    #[must_use]
    #[inline]
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }

    /// Preenche `mailgun_domain`.
    #[must_use]
    #[inline]
    pub fn mailgun_domain(mut self, mailgun_domain: impl Into<String>) -> Self {
        self.mailgun_domain = Some(mailgun_domain.into());
        self
    }

    /// Preenche `mailgun_region`.
    #[must_use]
    #[inline]
    pub fn mailgun_region(mut self, mailgun_region: impl Into<String>) -> Self {
        self.mailgun_region = Some(mailgun_region.into());
        self
    }

    /// Preenche `password`.
    #[must_use]
    #[inline]
    pub fn password(mut self, password: impl Into<Nullable<Secret>>) -> Self {
        self.password = password.into();
        self
    }

    /// Preenche `port`.
    #[must_use]
    #[inline]
    pub fn port(mut self, port: i32) -> Self {
        self.port = Some(port);
        self
    }

    /// Preenche `provider`.
    #[must_use]
    #[inline]
    pub fn provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    /// Preenche `tls`.
    #[must_use]
    #[inline]
    pub fn tls(mut self, tls: impl Into<String>) -> Self {
        self.tls = Some(tls.into());
        self
    }

    /// Preenche `username`.
    #[must_use]
    #[inline]
    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self
    }
}

/// Uma chave do catálogo padrão, com o contrato e o modelo embutido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StandardTemplateKeyDto {
    /// Versão ativa no escopo; `0` = sai o embutido.
    pub active_version: i32,
    /// `code`, `security_alert`, `invite` ou `password_reset`.
    pub category: MailerStandardCategory,
    /// HTML do modelo embutido da Ferrazio.
    pub default_html_template: String,
    /// Remetente pelo qual a chave sai quando a versão não escolhe um.
    pub default_sender_key: String,
    /// Assunto do modelo embutido da Ferrazio.
    pub default_subject_template: String,
    /// Texto do modelo embutido da Ferrazio.
    pub default_text_template: String,
    /// Nome legível.
    pub name: String,
    /// Chave lógica (ex.: `iam_password_reset`).
    pub template_key: String,
    /// Contrato fixo de variáveis.
    pub variables: Vec<StandardTemplateVariableDto>,
}

/// Uma variável do contrato de uma chave padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StandardTemplateVariableDto {
    /// O que a variável traz.
    pub description: String,
    /// `text` (texto livre), `code` (código de acesso: só como texto),
    /// `link` (link com token: texto ou `href` inteiro) ou `pixel` (imagem de
    /// abertura: só o `src` inteiro de um `<img>`).
    pub kind: MailerStandardVariableKind,
    /// Nome usado no modelo (`{{ nome }}`).
    pub name: String,
    /// `true` = o modelo tem de usar a variável.
    pub required: bool,
}

/// Uma versão do modelo próprio de uma chave padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StandardTemplateVersionDto {
    /// Última ativação (RFC3339); vazio = nunca ativada.
    pub activated_at: String,
    /// Gravação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Usuário que gravou a versão.
    pub created_by: String,
    /// HTML como escrito no editor (vazio = o próprio `html_template`).
    pub html_source: String,
    /// HTML (Jinja), o que é enviado.
    pub html_template: String,
    /// Snowflake.
    pub id: String,
    /// `true` = é a versão que sai.
    pub is_active: bool,
    /// Nome legível.
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Remetente escolhido (vazio = o padrão da chave).
    pub sender_key: String,
    /// Assunto (Jinja).
    pub subject_template: String,
    /// Chave padrão.
    pub template_key: String,
    /// Texto alternativo (vazio = ausente).
    pub text_template: String,
    /// Número da versão (1, 2...), por chave e escopo.
    pub version: i32,
}

/// As versões de uma chave padrão no escopo, da mais nova para a mais antiga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StandardTemplateVersionsListDto {
    /// Versões.
    pub items: Vec<StandardTemplateVersionDto>,
}

/// O catálogo de chaves padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StandardTemplatesListDto {
    /// Uma entrada por chave do catálogo.
    pub items: Vec<StandardTemplateKeyDto>,
}

/// Template de email.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TemplateDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Remetente pelo qual o template sai quando `sender_key` está vazio:
    /// `no_reply` para acesso e código, `contact` para o resto.
    pub default_sender_key: String,
    /// O HTML como foi escrito no editor, quando difere de `html_template`
    /// (emenda de 15/10/2026): o navegador de quem edita aplicou o
    /// CSS de `<link>` e do Tailwind em cada elemento e gravou o resultado em
    /// `html_template`, que é o que sai. Só serve para continuar a edição.
    /// Vazio = o HTML é o próprio `html_template`, e vazio no resumo da lista.
    pub html_source: String,
    /// Corpo HTML (Jinja, autoescape).
    pub html_template: String,
    /// Snowflake.
    pub id: String,
    /// Ativo.
    pub is_active: bool,
    /// Nome legível.
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Remetente que o template pede (emenda de 14/10/2026). Vazio
    /// = o padrão da chave, que vem em `default_sender_key`.
    pub sender_key: String,
    /// Assunto (Jinja).
    pub subject_template: String,
    /// Chave lógica (única por tenant/org); resolvida pelo gatilho na Fase 1.
    pub template_key: String,
    /// Corpo texto puro alternativo (vazio = ausente).
    pub text_template: String,
    /// Última atualização; `null` quando nunca mudou.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista paginada de templates (cursor opaco `next_page_token`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TemplatesListDto {
    /// Templates da página atual.
    pub items: Vec<TemplateDto>,
    /// Cursor da próxima página. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for TemplatesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for TemplatesListDto {
    type Item = TemplateDto;
    fn into_items(self) -> Vec<TemplateDto> {
        self.items
    }
}

/// Corpo de atualização de Template (PUT - campos completos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateTemplateBody {
    /// O HTML como escrito no editor, quando o enviado (`html_template`) é
    /// ele com o CSS aplicado em cada elemento. Só é guardado para a edição.
    /// Substitui o gravado: ausente ou vazio = o HTML é o próprio `html_template`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub html_source: Nullable<String>,
    /// Novo HTML, o que é enviado (teto como na criação).
    pub html_template: String,
    /// Ativo.
    pub is_active: bool,
    /// Novo nome.
    pub name: String,
    /// Remetente que o template pede. Como o resto do PUT, substitui o
    /// gravado: ausente volta ao padrão da chave do template.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sender_key: Nullable<String>,
    /// Novo assunto.
    pub subject_template: String,
    /// Novo texto alternativo (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub text_template: Nullable<String>,
}

impl UpdateTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        html_template: impl Into<String>,
        is_active: bool,
        name: impl Into<String>,
        subject_template: impl Into<String>,
    ) -> Self {
        Self {
            html_template: html_template.into(),
            is_active,
            name: name.into(),
            subject_template: subject_template.into(),
            html_source: Nullable::Absent,
            sender_key: Nullable::Absent,
            text_template: Nullable::Absent,
        }
    }

    /// Preenche `html_source`.
    #[must_use]
    #[inline]
    pub fn html_source(mut self, html_source: impl Into<Nullable<String>>) -> Self {
        self.html_source = html_source.into();
        self
    }

    /// Preenche `sender_key`.
    #[must_use]
    #[inline]
    pub fn sender_key(mut self, sender_key: impl Into<Nullable<String>>) -> Self {
        self.sender_key = sender_key.into();
        self
    }

    /// Preenche `text_template`.
    #[must_use]
    #[inline]
    pub fn text_template(mut self, text_template: impl Into<Nullable<String>>) -> Self {
        self.text_template = text_template.into();
        self
    }
}
