//! Tipos do módulo `sign`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Corpo de `POST /v1/sign/public/invite/marks`: o grupo, sempre
/// `initials`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAcceptMarksBody {
    /// O grupo aceito de uma vez.
    pub group: SignMarksGroup,
}

impl SignAcceptMarksBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(group: SignMarksGroup) -> Self {
        Self { group }
    }
}

/// A resposta do agente a uma escrita.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAgentAckDto {
    /// Quantos certificados ficaram, na oferta.
    pub accepted: i32,
    /// O passo do pareamento depois da escrita.
    pub state: SignIcpAgentStep,
}

/// Corpo de `POST /v1/sign/public/agent/certificates`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAgentCertificatesBody {
    /// Os certificados achados. Ficam só os de assinatura que valem agora,
    /// até oito.
    pub certificates: Vec<SignAgentOfferedCertificateDto>,
}

impl SignAgentCertificatesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        certificates: impl IntoIterator<Item = impl Into<SignAgentOfferedCertificateDto>>,
    ) -> Self {
        Self {
            certificates: certificates.into_iter().map(Into::into).collect(),
        }
    }
}

/// O que o agente tem a assinar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAgentJobDto {
    /// `rsa-pkcs1-sha256` ou `ecdsa-p256-sha256`.
    pub algorithm: String,
    /// SHA-256 do certificado escolhido, em hex.
    pub certificate_sha256: String,
    /// O nome do arquivo.
    pub document_name: String,
    /// SHA-256 do PDF original, em hex.
    pub document_sha256: String,
    /// Quanto tempo resta ao pareamento.
    pub expires_in_seconds: i32,
    /// A preparação; vazia quando não há o que assinar.
    pub preparation_id: String,
    /// O SET dos atributos assinados, em DER, em base64.
    pub signed_attrs: String,
    /// O passo do pareamento.
    pub state: SignIcpAgentStep,
    /// O título do envelope.
    pub title: String,
}

/// Um certificado que o agente achou no token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAgentOfferedCertificateDto {
    /// O certificado, em DER, em base64.
    pub certificate: String,
    /// As ACs que estavam no token, em DER, em base64. Até seis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<String>>,
}

impl SignAgentOfferedCertificateDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(certificate: impl Into<String>) -> Self {
        Self {
            certificate: certificate.into(),
            chain: None,
        }
    }

    /// Preenche `chain`.
    #[must_use]
    #[inline]
    pub fn chain(mut self, chain: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.chain = Some(chain.into_iter().map(Into::into).collect());
        self
    }
}

/// Corpo de `POST /v1/sign/public/agent/pair`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAgentPairBody {
    /// O que o agente diz de si (programa, versão, sistema).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// O código que a página mostrou, com ou sem hífen.
    pub code: String,
}

impl SignAgentPairBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            agent: None,
        }
    }

    /// Preenche `agent`.
    #[must_use]
    #[inline]
    pub fn agent(mut self, agent: impl Into<String>) -> Self {
        self.agent = Some(agent.into());
        self
    }
}

/// O agente pareado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAgentPairedDto {
    /// O token do agente, a mandar em `x-sign-agent-token`. Só sai aqui.
    pub agent_token: Secret,
    /// Quanto tempo resta ao pareamento.
    pub expires_in_seconds: i32,
    /// A organização de quem enviou.
    pub organization_name: String,
    /// Quem enviou.
    pub sender_name: String,
    /// Quem assina, como o envelope chama.
    pub signer_name: String,
    /// O título do envelope, para a pessoa conferir que entrou no certo.
    pub title: String,
}

/// Corpo de `POST /v1/sign/public/agent/signature`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignAgentSignatureBody {
    /// A preparação do pedido.
    pub preparation_id: String,
    /// A assinatura dos `signed_attrs`, em base64: PKCS#1 v1.5 (RSA) ou
    /// ECDSA P-256 em DER.
    pub signature: String,
}

impl SignAgentSignatureBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(preparation_id: impl Into<String>, signature: impl Into<String>) -> Self {
        Self {
            preparation_id: preparation_id.into(),
            signature: signature.into(),
        }
    }
}

string_enum! {
    /// Âncora de hora do envelope ou do dia: só documenta os valores, o fio é texto.
    pub enum SignAnchorState {
        None = "none",
        Queued = "queued",
        Pending = "pending",
        Confirmed = "confirmed",
        Dead = "dead",
    }
}

string_enum! {
    /// Política de autenticação de quem assina: só documenta os valores, o fio é texto.
    pub enum SignAuthPolicy {
        FzLinkV1 = "fz-link-v1",
        FzEmailOtpV1 = "fz-email-otp-v1",
        FzPasskeyV1 = "fz-passkey-v1",
        FzIcpV1 = "fz-icp-v1",
    }
}

/// Corpo de `POST /v1/sign/batches`: o modelo, o que as linhas dividem e as
/// linhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignBatchBody {
    /// Nome do arquivo. Vazio usa o nome do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_name: Option<String>,
    /// Dias até vencer, de 1 a 90. Zero usa o dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i32>,
    /// Por qual e-mail saem convite, lembrete, código e cópia final:
    /// `platform` (o SMTP da organização se houver, senão o da Ferrazio) ou
    /// `own` (só o remetente da organização no
    /// Mailer). Vazio usa o dos ajustes. `own` sem remetente cadastrado é
    /// `412` com `sign_mail_sender_not_configured`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_sender: Option<SignMailSender>,
    /// Mensagem que vai em cada convite. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// `parallel` (padrão) ou `sequential`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<SignSigningOrder>,
    /// `fz-link-v1`, `fz-email-otp-v1`, `fz-passkey-v1` ou `fz-icp-v1`.
    /// Vazio usa a dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<SignAuthPolicy>,
    /// Uma por destinatário, até 200.
    pub rows: Vec<SignBatchRowBody>,
    /// Quem cria declara que os documentos não são dos tipos que o serviço
    /// não cobre. Sem isto o serviço recusa (`sign_scope_not_confirmed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_confirmed: Option<bool>,
    /// `true` envia cada envelope assim que ele nasce; `false` deixa em
    /// rascunho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send: Option<bool>,
    /// Quem pede a assinatura. Vazio usa o dos ajustes da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    /// O modelo (Snowflake).
    pub template_id: String,
    /// A versão que a pessoa viu. Outra em vigor é `409` com
    /// `sign_template_changed`. Ausente aceita a versão em vigor. Todas as
    /// linhas saem desta versão, mesmo que o modelo mude no meio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub template_version: Nullable<i32>,
    /// Título de cada envelope. Vazio usa o título do modelo preenchido com
    /// os valores de cada linha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// O cofre. Vazio é o cofre padrão da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
}

impl SignBatchBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        rows: impl IntoIterator<Item = impl Into<SignBatchRowBody>>,
        template_id: impl Into<String>,
    ) -> Self {
        Self {
            rows: rows.into_iter().map(Into::into).collect(),
            template_id: template_id.into(),
            document_name: None,
            expires_in_days: None,
            mail_sender: None,
            message: None,
            order: None,
            policy: None,
            scope_confirmed: None,
            send: None,
            sender_name: None,
            template_version: Nullable::Absent,
            title: None,
            vault_id: None,
        }
    }

    /// Preenche `document_name`.
    #[must_use]
    #[inline]
    pub fn document_name(mut self, document_name: impl Into<String>) -> Self {
        self.document_name = Some(document_name.into());
        self
    }

    /// Preenche `expires_in_days`.
    #[must_use]
    #[inline]
    pub fn expires_in_days(mut self, expires_in_days: i32) -> Self {
        self.expires_in_days = Some(expires_in_days);
        self
    }

    /// Preenche `mail_sender`.
    #[must_use]
    #[inline]
    pub fn mail_sender(mut self, mail_sender: SignMailSender) -> Self {
        self.mail_sender = Some(mail_sender);
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Preenche `order`.
    #[must_use]
    #[inline]
    pub fn order(mut self, order: SignSigningOrder) -> Self {
        self.order = Some(order);
        self
    }

    /// Preenche `policy`.
    #[must_use]
    #[inline]
    pub fn policy(mut self, policy: SignAuthPolicy) -> Self {
        self.policy = Some(policy);
        self
    }

    /// Preenche `scope_confirmed`.
    #[must_use]
    #[inline]
    pub fn scope_confirmed(mut self, scope_confirmed: bool) -> Self {
        self.scope_confirmed = Some(scope_confirmed);
        self
    }

    /// Preenche `send`.
    #[must_use]
    #[inline]
    pub fn send(mut self, send: bool) -> Self {
        self.send = Some(send);
        self
    }

    /// Preenche `sender_name`.
    #[must_use]
    #[inline]
    pub fn sender_name(mut self, sender_name: impl Into<String>) -> Self {
        self.sender_name = Some(sender_name.into());
        self
    }

    /// Preenche `template_version`.
    #[must_use]
    #[inline]
    pub fn template_version(mut self, template_version: impl Into<Nullable<i32>>) -> Self {
        self.template_version = template_version.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Preenche `vault_id`.
    #[must_use]
    #[inline]
    pub fn vault_id(mut self, vault_id: impl Into<String>) -> Self {
        self.vault_id = Some(vault_id.into());
        self
    }
}

/// O lote com as linhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignBatchDetailDto {
    /// O lote.
    pub batch: SignBatchDto,
    /// As linhas, na ordem.
    pub rows: Vec<SignBatchRowDto>,
}

/// Um lote de envelopes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignBatchDto {
    /// Linhas canceladas antes de sair.
    pub cancelled: i32,
    /// Quando foi cancelado. `null` enquanto não foi.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Linhas com envelope.
    pub created: i32,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou: os envelopes nascem em nome desta pessoa.
    pub created_by: String,
    /// Nome do arquivo. Vazio: o do modelo.
    pub document_name: String,
    /// Dias para assinar. Zero: o dos ajustes.
    pub expires_in_days: i32,
    /// Linhas recusadas.
    pub failed: i32,
    /// ID (Snowflake).
    pub id: String,
    /// Remetente dos e-mails. Vazio: o dos ajustes.
    pub mail_sender: String,
    /// Mensagem dos convites.
    pub message: String,
    /// Ordem. Vazia: `parallel`.
    pub order: String,
    /// Política. Vazia: a dos ajustes.
    pub policy: String,
    /// Linhas esperando.
    pub queued: i32,
    /// Quantas linhas.
    pub row_count: i32,
    /// Cada envelope é enviado assim que nasce.
    pub send: bool,
    /// Quem pede. Vazio: o dos ajustes.
    pub sender_name: String,
    /// O modelo.
    pub template_id: String,
    /// O nome do modelo quando o lote foi criado.
    pub template_name: String,
    /// SHA-256 (hex) do conteúdo dessa versão.
    pub template_sha256: String,
    /// A versão de que todas as linhas saem.
    pub template_version: i32,
    /// Título de cada envelope. Vazio: o do modelo, preenchido.
    pub title: String,
    /// O cofre de todos os envelopes do lote. Vazio é o padrão.
    pub vault_id: String,
}

/// Uma linha do lote: os valores dos campos e quem assina.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignBatchRowBody {
    /// Quem assina, na ordem.
    pub signers: Vec<SignBatchSignerDto>,
    /// Valor de cada campo, pela chave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, String>>,
}

impl SignBatchRowBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(signers: impl IntoIterator<Item = impl Into<SignBatchSignerDto>>) -> Self {
        Self {
            signers: signers.into_iter().map(Into::into).collect(),
            values: None,
        }
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: BTreeMap<String, String>) -> Self {
        self.values = Some(values);
        self
    }
}

/// Uma linha do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignBatchRowDto {
    /// Quantas vezes o serviço tentou.
    pub attempts: i32,
    /// O envelope, quando `created`.
    pub envelope_id: String,
    /// Os nomes de quem assina.
    pub label: String,
    /// A posição no lote, a partir de 1.
    pub n: i32,
    /// O código da recusa, quando `failed`.
    pub reason: String,
    /// `queued`, `created`, `failed` ou `cancelled`.
    pub status: SignBatchRowStatus,
    /// Última mudança (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

string_enum! {
    /// Estado de uma linha do lote: só documenta os valores, o fio é texto.
    pub enum SignBatchRowStatus {
        Queued = "queued",
        Created = "created",
        Failed = "failed",
        Cancelled = "cancelled",
    }
}

/// Uma pessoa de uma linha do lote. Sem quadro de selo: o lugar sai da vaga
/// que o modelo desenha para cada pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignBatchSignerDto {
    /// E-mail que recebe o convite e o código.
    pub email: String,
    /// Opcional. Quando vem, quem assina precisa digitar o mesmo CPF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_cpf: Option<String>,
    /// Nome de quem assina, como aparece no convite.
    pub name: String,
    /// Opcional: celular com DDI, ou com DDD para o Brasil.
    /// Com ele o convite e os lembretes saem também por WhatsApp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// `signer` (padrão), `witness`, `approver` ou `copy` (só acompanha).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<SignSignerRole>,
}

impl SignBatchSignerDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            expected_cpf: None,
            phone: None,
            role: None,
        }
    }

    /// Preenche `expected_cpf`.
    #[must_use]
    #[inline]
    pub fn expected_cpf(mut self, expected_cpf: impl Into<String>) -> Self {
        self.expected_cpf = Some(expected_cpf.into());
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// Preenche `role`.
    #[must_use]
    #[inline]
    pub fn role(mut self, role: SignSignerRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// Página de lotes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignBatchesPageDto {
    /// Os lotes da página, do mais novo para o mais antigo.
    pub batches: Vec<SignBatchDto>,
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SignBatchesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignBatchesPageDto {
    type Item = SignBatchDto;
    fn into_items(self) -> Vec<SignBatchDto> {
        self.batches
    }
}

/// Corpo de `POST /v1/sign/envelopes/{id}/cancel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignCancelBody {
    /// Por que o envelope foi cancelado. Entra na cadeia de eventos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl SignCancelBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { reason: None }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// Resposta do pedido de código.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignCodeSentDto {
    /// O e-mail que recebeu o código, mascarado.
    pub email_masked: String,
    /// Segundos de validade do código.
    pub expires_in_seconds: i32,
    /// Segundos até poder pedir outro.
    pub retry_after_seconds: i32,
}

/// Corpo de `POST /v1/sign/public/verify`. Os dois campos chegam
/// como vierem: nada aqui recusa, porque a resposta não pode dizer o que
/// estava errado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignCopyRequestBody {
    /// O código do relatório (XXXX-XXXX-XXXX-XXXX).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// O e-mail de quem participou do envelope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

impl SignCopyRequestBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            code: None,
            email: None,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }
}

/// A resposta de `POST /v1/sign/public/verify`: sempre esta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignCopyRequestedDto {
    /// O aviso, igual para todo pedido.
    pub message: String,
}

/// O registro de um dia (UTC): a raiz Merkle de todos os manifestos selados
/// nele, selada pela chave de selo e ligada ao registro do dia anterior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignDayDto {
    /// Quando o dia foi fechado (RFC 3339).
    pub closed_at: DateTime<Utc>,
    /// O dia, `AAAA-MM-DD` (UTC).
    pub day: NaiveDate,
    /// SHA-256 da chave pública que selou, em hex.
    pub key_fingerprint: String,
    /// Identificador da chave que selou o registro.
    pub kid: String,
    /// SHA-256 do registro do dia anterior, em hex. Vazio só no primeiro dia.
    pub previous_sha256: String,
    /// A raiz da árvore, em hex.
    pub root: String,
    /// A assinatura Ed25519 do registro: 64 bytes em base64.
    pub signature: String,
    /// O registro em JSON canônico, como foi assinado.
    pub statement: String,
    /// SHA-256 do registro (`dia.json`), em hex. É o que se compara com o
    /// pacote.
    pub statement_sha256: String,
    /// Altura do bloco da âncora. Zero sem âncora confirmada.
    #[serde(with = "crate::wire::exact")]
    pub timestamp_height: i64,
    /// A prova de data do registro (OpenTimestamps), em base64. Vazia
    /// enquanto não existe.
    pub timestamp_proof: String,
    /// `none`, `queued`, `pending`, `confirmed` ou `dead`.
    pub timestamp_state: SignAnchorState,
}

/// Página de registros do dia, do mais novo para o mais antigo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignDaysPageDto {
    /// Os registros da página.
    pub days: Vec<SignDayDto>,
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SignDaysPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignDaysPageDto {
    type Item = SignDayDto;
    fn into_items(self) -> Vec<SignDayDto> {
        self.days
    }
}

/// Corpo de `POST /v1/sign/public/invite/decline`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignDeclineBody {
    /// Por que a pessoa recusa. Entra na cadeia de eventos e o remetente lê.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl SignDeclineBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { reason: None }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// Corpo de `POST /v1/sign/envelopes/{id}/discard`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignDiscardBody {
    /// `retention_ended`, `holder_request`, `sent_by_mistake` ou `other`.
    /// Vocabulário fechado: o motivo fica na lápide para sempre.
    pub reason: SignDiscardReason,
}

impl SignDiscardBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: SignDiscardReason) -> Self {
        Self { reason }
    }
}

/// A lápide de um envelope descartado: o comprovante da exclusão. Só hashes
/// e datas, sem nome, e-mail, CPF, IP, título nem mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignDiscardDto {
    /// Quem pediu, como `user:<id>`.
    pub actor: String,
    /// Fechamento sem conclusão (RFC 3339). `null` quando não fechou.
    pub closed_at: Option<DateTime<Utc>>,
    /// Conclusão (RFC 3339). `null` quando não concluiu.
    pub completed_at: Option<DateTime<Utc>>,
    /// Quando (RFC 3339).
    pub discarded_at: DateTime<Utc>,
    /// SHA-256 do documento, em hex.
    pub document_sha256: String,
    /// ID do envelope que existiu (Snowflake).
    pub envelope_id: String,
    /// O Files já confirmou a exclusão do original.
    pub file_discarded: bool,
    /// SHA-256 do manifesto selado, em hex. Vazio sem selo.
    pub manifest_sha256: String,
    /// O motivo.
    pub reason: SignDiscardReason,
    /// Chave que selou. Vazio sem selo.
    pub seal_kid: String,
    /// O estado em que estava: `completed`, `declined`, `expired` ou
    /// `cancelled`.
    pub status: SignDiscardedStatus,
    /// Código do verificador, que segue respondendo "descartado".
    pub verify_code: String,
}

string_enum! {
    /// Motivo do descarte, gravado na lápide: só documenta os valores, o fio é texto.
    pub enum SignDiscardReason {
        RetentionEnded = "retention_ended",
        HolderRequest = "holder_request",
        SentByMistake = "sent_by_mistake",
        Other = "other",
    }
}

string_enum! {
    /// Estado em que o envelope descartado estava (só os de fim): só documenta os valores, o fio é texto.
    pub enum SignDiscardedStatus {
        Completed = "completed",
        Declined = "declined",
        Expired = "expired",
        Cancelled = "cancelled",
    }
}

/// O envelope aberto: dados, signatários e a cadeia de eventos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignEnvelopeDetailDto {
    /// O envelope.
    pub envelope: SignEnvelopeDto,
    /// A cadeia de eventos, do primeiro ao último.
    pub events: Vec<SignEventDto>,
    /// Quem assina, na ordem.
    pub signers: Vec<SignSignerDto>,
}

/// O envelope, sem signatários nem eventos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignEnvelopeDto {
    /// Altura do bloco da âncora confirmada. Zero antes disso.
    #[serde(with = "crate::wire::exact")]
    pub anchor_height: i64,
    /// Âncora de hora: `none`, `queued`, `pending`, `confirmed` ou `dead`.
    pub anchor_state: SignAnchorState,
    /// O motivo do fechamento, quando houve.
    pub close_reason: String,
    /// Fechamento sem conclusão (RFC 3339): recusa, vencimento ou cancelamento.
    /// `null` quando não fechou.
    pub closed_at: Option<DateTime<Utc>>,
    /// SHA-256 em hex do documento completo: o assinado seguido
    /// das páginas do certificado. Vazio sem ele (política ICP-Brasil ou
    /// envelope selado antes dele).
    pub complete_sha256: String,
    /// Tamanho do documento completo em bytes. Zero sem ele.
    #[serde(with = "crate::wire::exact")]
    pub complete_size: i64,
    /// Conclusão (RFC 3339). `null` se não concluiu.
    pub completed_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Usuário que criou (Snowflake).
    pub created_by: String,
    /// A partir de quando quem administra pode descartar o envelope (RFC
    /// 3339). `null` enquanto ele está aberto ou concluído sem selo.
    pub discardable_at: Option<DateTime<Utc>>,
    /// Nome do arquivo recebido.
    pub document_name: String,
    /// SHA-256 do PDF, em hex: o primeiro elo da cadeia.
    pub document_sha256: String,
    /// Tamanho do PDF em bytes.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// Vencimento (RFC 3339). `null` no rascunho.
    pub expires_at: Option<DateTime<Utc>>,
    /// Dias de validade pedidos na criação.
    pub expires_in_days: i32,
    /// Id do envelope (Snowflake).
    pub id: String,
    /// `platform` (o e-mail da Ferrazio) ou `own` (o da organização): o
    /// remetente que o envelope guardou ao nascer.
    pub mail_sender: SignMailSender,
    /// Mensagem do convite.
    pub message: String,
    /// `parallel` ou `sequential`.
    pub order: SignSigningOrder,
    /// Nome com que a organização que enviou está cadastrada. Vem do cadastro,
    /// não do pedido, e aparece ao lado de `sender_name`. Vazio em envelope
    /// criado antes de o nome ser guardado.
    pub organization_name: String,
    /// Módulo que pediu a assinatura, quando houve.
    pub origin_kind: String,
    /// Registro de origem naquele módulo.
    pub origin_ref: String,
    /// `fz-link-v1`, `fz-email-otp-v1`, `fz-passkey-v1` ou `fz-icp-v1`.
    pub policy: SignAuthPolicy,
    /// O plano de lembretes que o envelope guardou ao nascer.
    pub reminders: SignReminderPlanDto,
    /// `true` quando o pacote de evidências já pode ser baixado.
    pub sealed: bool,
    /// Quem pede a assinatura.
    pub sender_name: String,
    /// Envio (RFC 3339). `null` no rascunho.
    pub sent_at: Option<DateTime<Utc>>,
    /// Quantos já assinaram.
    pub signed_count: i32,
    /// SHA-256 em hex do documento assinado (o original seguido dos selos
    /// visuais). Vazio quando o selo saiu sem desenho ou ainda não saiu.
    pub signed_sha256: String,
    /// Tamanho do documento assinado em bytes. Zero sem ele.
    #[serde(with = "crate::wire::exact")]
    pub signed_size: i64,
    /// Quantos precisam assinar.
    pub signer_count: i32,
    /// `draft`, `sent`, `completed`, `declined`, `expired` ou `cancelled`.
    pub status: SignEnvelopeStatus,
    /// Título.
    pub title: String,
    /// O cofre. Vazio é o cofre padrão da organização.
    pub vault_id: String,
    /// Código do verificador (`XXXX-XXXX-XXXX-XXXX`).
    pub verify_code: String,
    /// `true` quando o convite e os lembretes saem também por WhatsApp a
    /// quem tem telefone. Congelado ao nascer.
    pub whatsapp: bool,
}

/// O campo `meta` do multipart de `POST /v1/sign/envelopes`: tudo do envelope
/// menos os bytes do PDF.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignEnvelopeMeta {
    /// Tamanho do PDF em bytes, como o cliente o tem. É o que torna um
    /// arquivo cortado no caminho detectável.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// Dias até vencer, de 1 a 90. Zero usa o dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i32>,
    /// Por qual e-mail saem convite, lembrete, código e cópia final:
    /// `platform` (o SMTP da organização se houver, senão o da Ferrazio) ou
    /// `own` (só o remetente da organização no
    /// Mailer). Vazio usa o dos ajustes. `own` sem remetente cadastrado é
    /// `412` com `sign_mail_sender_not_configured`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_sender: Option<SignMailSender>,
    /// Mensagem que vai no convite. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// `parallel` (padrão) ou `sequential`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<SignSigningOrder>,
    /// Módulo que pediu a assinatura (`hr`, `sales`). Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_kind: Option<String>,
    /// Registro de origem naquele módulo. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_ref: Option<String>,
    /// `fz-link-v1`, `fz-email-otp-v1`, `fz-passkey-v1` ou `fz-icp-v1`.
    /// Vazio usa a dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<SignAuthPolicy>,
    /// O plano de lembretes do envelope. Ausente herda o dos
    /// ajustes, cortado ao prazo; presente, todo passo e o aviso têm de
    /// caber no prazo (`400` em `reminders.*`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reminders: Nullable<SignReminderPlanDto>,
    /// Quem cria declara que o documento não é dos tipos que o serviço não
    /// cobre. Sem isto o serviço recusa (`sign_scope_not_confirmed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_confirmed: Option<bool>,
    /// `true` envia na mesma chamada; `false` deixa em rascunho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send: Option<bool>,
    /// Quem pede a assinatura. Vazio usa o dos ajustes da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    /// Quem assina, na ordem (a posição conta quando `order = sequential`).
    pub signers: Vec<SignSignerInput>,
    /// Título do envelope, como aparece no convite e no relatório.
    pub title: String,
    /// O cofre. Vazio é o cofre padrão da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
    /// `true` manda o convite e os lembretes só por e-mail.
    /// Por padrão saem também por WhatsApp a quem tem telefone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whatsapp_off: Option<bool>,
}

impl SignEnvelopeMeta {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        document_size: i64,
        signers: impl IntoIterator<Item = impl Into<SignSignerInput>>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            document_size,
            signers: signers.into_iter().map(Into::into).collect(),
            title: title.into(),
            expires_in_days: None,
            mail_sender: None,
            message: None,
            order: None,
            origin_kind: None,
            origin_ref: None,
            policy: None,
            reminders: Nullable::Absent,
            scope_confirmed: None,
            send: None,
            sender_name: None,
            vault_id: None,
            whatsapp_off: None,
        }
    }

    /// Preenche `expires_in_days`.
    #[must_use]
    #[inline]
    pub fn expires_in_days(mut self, expires_in_days: i32) -> Self {
        self.expires_in_days = Some(expires_in_days);
        self
    }

    /// Preenche `mail_sender`.
    #[must_use]
    #[inline]
    pub fn mail_sender(mut self, mail_sender: SignMailSender) -> Self {
        self.mail_sender = Some(mail_sender);
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Preenche `order`.
    #[must_use]
    #[inline]
    pub fn order(mut self, order: SignSigningOrder) -> Self {
        self.order = Some(order);
        self
    }

    /// Preenche `origin_kind`.
    #[must_use]
    #[inline]
    pub fn origin_kind(mut self, origin_kind: impl Into<String>) -> Self {
        self.origin_kind = Some(origin_kind.into());
        self
    }

    /// Preenche `origin_ref`.
    #[must_use]
    #[inline]
    pub fn origin_ref(mut self, origin_ref: impl Into<String>) -> Self {
        self.origin_ref = Some(origin_ref.into());
        self
    }

    /// Preenche `policy`.
    #[must_use]
    #[inline]
    pub fn policy(mut self, policy: SignAuthPolicy) -> Self {
        self.policy = Some(policy);
        self
    }

    /// Preenche `reminders`.
    #[must_use]
    #[inline]
    pub fn reminders(mut self, reminders: impl Into<Nullable<SignReminderPlanDto>>) -> Self {
        self.reminders = reminders.into();
        self
    }

    /// Preenche `scope_confirmed`.
    #[must_use]
    #[inline]
    pub fn scope_confirmed(mut self, scope_confirmed: bool) -> Self {
        self.scope_confirmed = Some(scope_confirmed);
        self
    }

    /// Preenche `send`.
    #[must_use]
    #[inline]
    pub fn send(mut self, send: bool) -> Self {
        self.send = Some(send);
        self
    }

    /// Preenche `sender_name`.
    #[must_use]
    #[inline]
    pub fn sender_name(mut self, sender_name: impl Into<String>) -> Self {
        self.sender_name = Some(sender_name.into());
        self
    }

    /// Preenche `vault_id`.
    #[must_use]
    #[inline]
    pub fn vault_id(mut self, vault_id: impl Into<String>) -> Self {
        self.vault_id = Some(vault_id.into());
        self
    }

    /// Preenche `whatsapp_off`.
    #[must_use]
    #[inline]
    pub fn whatsapp_off(mut self, whatsapp_off: bool) -> Self {
        self.whatsapp_off = Some(whatsapp_off);
        self
    }
}

string_enum! {
    /// Estado do envelope: só documenta os valores, o fio é texto.
    pub enum SignEnvelopeStatus {
        Draft = "draft",
        Sent = "sent",
        Completed = "completed",
        Declined = "declined",
        Expired = "expired",
        Cancelled = "cancelled",
    }
}

/// Página de envelopes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignEnvelopesPageDto {
    /// Os envelopes da página.
    pub envelopes: Vec<SignEnvelopeDto>,
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SignEnvelopesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignEnvelopesPageDto {
    type Item = SignEnvelopeDto;
    fn into_items(self) -> Vec<SignEnvelopeDto> {
        self.envelopes
    }
}

/// Um elo da cadeia de eventos do envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignEventDto {
    /// O evento em JSON canônico, como entrou no hash.
    pub canonical: String,
    /// Hash do elo, em hex.
    pub hash: String,
    /// `created`, `sent`, `invite_sent`, `viewed`, `otp_sent`, `otp_failed`,
    /// `passkey_requested`, `icp_prepared`, `cpf_failed`, `marks_accepted`,
    /// `signed`, `declined`, `expired`, `cancelled`, `completed`, `sealed`,
    /// `anchored`, `copy_reissued` ou `copy_requested`.
    pub kind: SignEventKind,
    /// Quando aconteceu (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// Posição na cadeia, a partir de 1.
    pub seq: i32,
    /// Signatário a que o evento se refere. Vazio em evento do envelope.
    pub signer_id: String,
}

string_enum! {
    /// Elo da cadeia de evidências do envelope: só documenta os valores, o fio é texto.
    pub enum SignEventKind {
        Created = "created",
        Sent = "sent",
        InviteSent = "invite_sent",
        InviteBounced = "invite_bounced",
        EmailOpened = "email_opened",
        Viewed = "viewed",
        WhatsappSent = "whatsapp_sent",
        WhatsappFailed = "whatsapp_failed",
        WhatsappRead = "whatsapp_read",
        OtpSent = "otp_sent",
        OtpFailed = "otp_failed",
        PasskeyRequested = "passkey_requested",
        IcpPrepared = "icp_prepared",
        CpfFailed = "cpf_failed",
        MarksAccepted = "marks_accepted",
        Signed = "signed",
        Declined = "declined",
        Expired = "expired",
        Extended = "extended",
        Cancelled = "cancelled",
        Completed = "completed",
        Sealed = "sealed",
        Anchored = "anchored",
        CopyReissued = "copy_reissued",
        CopyRequested = "copy_requested",
    }
}

/// Corpo de `POST /v1/sign/envelopes/{id}/extend`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignExtendBody {
    /// Dias, a contar de agora, até o novo prazo, de 1 a 90. O novo prazo
    /// tem de cair depois do atual.
    pub days: i32,
}

impl SignExtendBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(days: i32) -> Self {
        Self { days }
    }
}

/// O conteúdo de um campo de formulário (`POST /v1/sign/fields`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFieldBody {
    /// Descrição, até 500 caracteres. Aceita várias linhas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `text`, `multiline`, `name`, `date`, `number`, `document`, `email`,
    /// `phone`, `postal_code`, `country`, `state`, `city` ou `address`.
    pub kind: SignFormFieldKind,
    /// Limite de caracteres, de 1 a 2000. Zero usa o padrão do tipo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_len: Option<i32>,
    /// Nome, único entre os campos ativos da organização. Uma linha.
    pub name: String,
    /// O dado do cadastro de pessoas que preenche o campo: vazio ou `none`,
    /// ou um dado da própria parte (`document`), de quem representa a
    /// empresa da parte (`representative.document`) ou de um sócio dela
    /// (`partner.document`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<SignFormProfileKey>,
    /// Sem valor, o envelope não é criado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Tudo em maiúsculas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uppercase: Option<bool>,
}

impl SignFieldBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: SignFormFieldKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            description: None,
            max_len: None,
            profile: None,
            required: None,
            uppercase: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `max_len`.
    #[must_use]
    #[inline]
    pub fn max_len(mut self, max_len: i32) -> Self {
        self.max_len = Some(max_len);
        self
    }

    /// Preenche `profile`.
    #[must_use]
    #[inline]
    pub fn profile(mut self, profile: SignFormProfileKey) -> Self {
        self.profile = Some(profile);
        self
    }

    /// Preenche `required`.
    #[must_use]
    #[inline]
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Preenche `uppercase`.
    #[must_use]
    #[inline]
    pub fn uppercase(mut self, uppercase: bool) -> Self {
        self.uppercase = Some(uppercase);
        self
    }
}

/// Um campo de formulário, na versão em vigor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFieldDto {
    /// Quando foi arquivado. `null` enquanto ativo.
    pub archived_at: Option<DateTime<Utc>>,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by: String,
    /// Descrição.
    pub description: String,
    /// ID (Snowflake).
    pub id: String,
    /// Tipo.
    pub kind: SignFormFieldKind,
    /// Limite de caracteres.
    pub max_len: i32,
    /// Nome.
    pub name: String,
    /// O dado do cadastro que preenche o campo (`none` quando nenhum).
    pub profile: SignFormProfileKey,
    /// Obrigatório.
    pub required: bool,
    /// Quando (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Quem mudou por último.
    pub updated_by: String,
    /// Tudo em maiúsculas.
    pub uppercase: bool,
    /// Versão em vigor.
    pub version: i32,
}

/// Corpo de `PUT /v1/sign/fields/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFieldUpdateBody {
    /// A versão que a pessoa editou. Outra em vigor é `409` com
    /// `sign_field_changed`.
    pub expected_version: i32,
    /// O conteúdo novo.
    pub field: SignFieldBody,
}

impl SignFieldUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i32, field: SignFieldBody) -> Self {
        Self {
            expected_version,
            field,
        }
    }
}

/// O valor que quem assina deu a um campo dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFieldValueDto {
    /// O número do campo no convite.
    pub number: i32,
    /// O texto digitado. O serviço confere pelo tipo do campo.
    pub value: String,
}

impl SignFieldValueDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(number: i32, value: impl Into<String>) -> Self {
        Self {
            number,
            value: value.into(),
        }
    }
}

/// Página de campos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFieldsPageDto {
    /// Os campos da página, do mais novo para o mais antigo.
    pub fields: Vec<SignFieldDto>,
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SignFieldsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignFieldsPageDto {
    type Item = SignFieldDto;
    fn into_items(self) -> Vec<SignFieldDto> {
        self.fields
    }
}

/// O conteúdo de um formulário: partes, caixas e valores padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormBody {
    /// Valores padrão, só da parte `own` e de campo com caixa nela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defaults: Option<Vec<SignFormValueDto>>,
    /// Nome, único entre os formulários ativos da organização.
    pub name: String,
    /// As partes, de 1 a 6.
    pub parties: Vec<SignFormPartyDto>,
    /// As caixas, até 300. Um campo pode ter várias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<Vec<SignFormSlotDto>>,
}

impl SignFormBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        name: impl Into<String>,
        parties: impl IntoIterator<Item = impl Into<SignFormPartyDto>>,
    ) -> Self {
        Self {
            name: name.into(),
            parties: parties.into_iter().map(Into::into).collect(),
            defaults: None,
            slots: None,
        }
    }

    /// Preenche `defaults`.
    #[must_use]
    #[inline]
    pub fn defaults(
        mut self,
        defaults: impl IntoIterator<Item = impl Into<SignFormValueDto>>,
    ) -> Self {
        self.defaults = Some(defaults.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `slots`.
    #[must_use]
    #[inline]
    pub fn slots(mut self, slots: impl IntoIterator<Item = impl Into<SignFormSlotDto>>) -> Self {
        self.slots = Some(slots.into_iter().map(Into::into).collect());
        self
    }
}

/// O quadro de uma caixa, nas unidades do selo: décimos de milésimo da
/// página, a partir do canto de cima à esquerda. Menor que o do selo: a
/// caixa é uma linha em branco do documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormBoxDto {
    /// Altura.
    pub h: i32,
    /// A página, a partir de 1.
    pub page: i32,
    /// Largura.
    pub w: i32,
    /// Distância da borda esquerda.
    pub x: i32,
    /// Distância da borda de cima.
    pub y: i32,
}

impl SignFormBoxDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(h: i32, page: i32, w: i32, x: i32, y: i32) -> Self {
        Self { h, page, w, x, y }
    }
}

/// Um formulário com os campos que as caixas dele usam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormDetailDto {
    /// Os campos das caixas, arquivados inclusive.
    pub fields: Vec<SignFieldDto>,
    /// O formulário.
    pub form: SignFormDto,
}

/// Um formulário, na versão em vigor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormDto {
    /// Quando foi arquivado. `null` enquanto ativo.
    pub archived_at: Option<DateTime<Utc>>,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by: String,
    /// Os valores padrão da parte `own`.
    pub defaults: Vec<SignFormValueDto>,
    /// Nome do PDF em branco.
    pub document_name: String,
    /// SHA-256 (hex) do PDF em branco.
    pub document_sha256: String,
    /// Tamanho do PDF em branco.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// ID (Snowflake).
    pub id: String,
    /// Nome.
    pub name: String,
    /// Páginas.
    pub page_count: i32,
    /// As partes.
    pub parties: Vec<SignFormPartyDto>,
    /// As caixas.
    pub slots: Vec<SignFormSlotDto>,
    /// Quando (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Quem mudou por último.
    pub updated_by: String,
    /// Versão em vigor.
    pub version: i32,
}

string_enum! {
    /// Tipo de um campo do catálogo de formulários: só documenta os valores, o fio é texto.
    pub enum SignFormFieldKind {
        Text = "text",
        Multiline = "multiline",
        Name = "name",
        Date = "date",
        Number = "number",
        Document = "document",
        Email = "email",
        Phone = "phone",
        PostalCode = "postal_code",
        Country = "country",
        State = "state",
        City = "city",
        Address = "address",
    }
}

/// O campo `meta` do multipart de `POST /v1/sign/forms`: o conteúdo e o
/// tamanho do PDF em branco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormMeta {
    /// Tamanho do PDF em bytes, como o cliente o tem.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// O conteúdo.
    pub form: SignFormBody,
}

impl SignFormMeta {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(document_size: i64, form: SignFormBody) -> Self {
        Self {
            document_size,
            form,
        }
    }
}

/// Uma parte do formulário ("Contratada", "Contratante").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormPartyDto {
    /// `own` (a própria organização, no máximo uma) ou `person` (uma pessoa
    /// do cadastro, escolhida no envio).
    pub kind: SignFormPartyKind,
    /// Nome, até 60 caracteres, único no formulário.
    pub name: String,
}

impl SignFormPartyDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: SignFormPartyKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
        }
    }
}

string_enum! {
    /// Parte de um formulário: só documenta os valores, o fio é texto.
    pub enum SignFormPartyKind {
        Own = "own",
        Person = "person",
    }
}

/// Quem assina por uma parte `person`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormPartySignerDto {
    /// A parte, pela posição em `parties`.
    pub party: i32,
    /// A posição em `signers`, a partir de 0. Cópia não preenche.
    pub signer: i32,
}

impl SignFormPartySignerDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(party: i32, signer: i32) -> Self {
        Self { party, signer }
    }
}

/// A pessoa do cadastro escolhida para uma parte `person`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormPickDto {
    /// A parte, pela posição em `parties`.
    pub party: i32,
    /// A pessoa (Snowflake).
    pub person_id: String,
}

impl SignFormPickDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(party: i32, person_id: impl Into<String>) -> Self {
        Self {
            party,
            person_id: person_id.into(),
        }
    }
}

string_enum! {
    /// Dado do cadastro de pessoas que preenche um campo: só documenta os valores, o fio é texto.
    /// Sem prefixo é da própria parte; `representative.` é de quem representa a empresa da parte e `partner.`
    /// de um sócio dela.
    pub enum SignFormProfileKey {
        None = "none",
        Name = "name",
        LegalName = "legal_name",
        TradeName = "trade_name",
        Document = "document",
        BirthDate = "birth_date",
        MaritalStatus = "marital_status",
        Email = "email",
        Phone = "phone",
        PostalCode = "postal_code",
        Street = "street",
        Number = "number",
        Complement = "complement",
        Neighborhood = "neighborhood",
        City = "city",
        State = "state",
        Country = "country",
        Address = "address",
        RepresentativeName = "representative.name",
        RepresentativeLegalName = "representative.legal_name",
        RepresentativeTradeName = "representative.trade_name",
        RepresentativeDocument = "representative.document",
        RepresentativeBirthDate = "representative.birth_date",
        RepresentativeMaritalStatus = "representative.marital_status",
        RepresentativeEmail = "representative.email",
        RepresentativePhone = "representative.phone",
        RepresentativePostalCode = "representative.postal_code",
        RepresentativeStreet = "representative.street",
        RepresentativeNumber = "representative.number",
        RepresentativeComplement = "representative.complement",
        RepresentativeNeighborhood = "representative.neighborhood",
        RepresentativeCity = "representative.city",
        RepresentativeState = "representative.state",
        RepresentativeCountry = "representative.country",
        RepresentativeAddress = "representative.address",
        PartnerName = "partner.name",
        PartnerLegalName = "partner.legal_name",
        PartnerTradeName = "partner.trade_name",
        PartnerDocument = "partner.document",
        PartnerBirthDate = "partner.birth_date",
        PartnerMaritalStatus = "partner.marital_status",
        PartnerEmail = "partner.email",
        PartnerPhone = "partner.phone",
        PartnerPostalCode = "partner.postal_code",
        PartnerStreet = "partner.street",
        PartnerNumber = "partner.number",
        PartnerComplement = "partner.complement",
        PartnerNeighborhood = "partner.neighborhood",
        PartnerCity = "partner.city",
        PartnerState = "partner.state",
        PartnerCountry = "partner.country",
        PartnerAddress = "partner.address",
    }
}

/// Uma caixa: onde um campo de uma parte é escrito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormSlotDto {
    /// Onde.
    pub area: SignFormBoxDto,
    /// O campo (Snowflake).
    pub field_id: String,
    /// A parte, pela posição em `parties` (a partir de 0).
    pub party: i32,
}

impl SignFormSlotDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(area: SignFormBoxDto, field_id: impl Into<String>, party: i32) -> Self {
        Self {
            area,
            field_id: field_id.into(),
            party,
        }
    }
}

/// Corpo de `PUT /v1/sign/forms/{id}`. O PDF em branco não muda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormUpdateBody {
    /// A versão que a pessoa editou. Outra em vigor é `409` com
    /// `sign_form_changed`.
    pub expected_version: i32,
    /// O conteúdo novo.
    pub form: SignFormBody,
}

impl SignFormUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i32, form: SignFormBody) -> Self {
        Self {
            expected_version,
            form,
        }
    }
}

/// Um valor de um campo numa parte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormValueDto {
    /// O campo (Snowflake).
    pub field_id: String,
    /// `profile` (veio do cadastro), `typed` (digitado) ou vazio. Só vai à
    /// cadeia do envelope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// A parte, pela posição em `parties`.
    pub party: i32,
    /// O valor, até 2000 caracteres.
    pub value: String,
}

impl SignFormValueDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(field_id: impl Into<String>, party: i32, value: impl Into<String>) -> Self {
        Self {
            field_id: field_id.into(),
            party,
            value: value.into(),
            origin: None,
        }
    }

    /// Preenche `origin`.
    #[must_use]
    #[inline]
    pub fn origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = Some(origin.into());
        self
    }
}

/// Página de formulários.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFormsPageDto {
    /// Os formulários da página, do mais novo para o mais antigo.
    pub forms: Vec<SignFormDto>,
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SignFormsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignFormsPageDto {
    type Item = SignFormDto;
    fn into_items(self) -> Vec<SignFormDto> {
        self.forms
    }
}

/// Corpo de `POST /v1/sign/forms/{id}/envelopes`: o envelope sem o PDF, a
/// pessoa de cada parte e os valores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFromFormBody {
    /// Nome do arquivo. Vazio usa o do PDF em branco.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_name: Option<String>,
    /// Dias até vencer, de 1 a 90. Zero usa o dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i32>,
    /// A versão que a pessoa viu. Outra em vigor é `409` com
    /// `sign_form_changed`. Ausente aceita a versão em vigor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub form_version: Nullable<i32>,
    /// `platform` ou `own`. Vazio usa o dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_sender: Option<SignMailSender>,
    /// Mensagem que vai no convite. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// `parallel` (padrão) ou `sequential`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<SignSigningOrder>,
    /// Módulo que pediu a assinatura (`hr`, `sales`). Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_kind: Option<String>,
    /// Registro de origem naquele módulo. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_ref: Option<String>,
    /// Quem assina por cada parte `person`. O campo da parte
    /// deixado sem valor fica para esta pessoa preencher ao assinar; o
    /// obrigatório vazio só é recusado quando a parte não tem quem assine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party_signers: Option<Vec<SignFormPartySignerDto>>,
    /// A pessoa de cada parte `person`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picks: Option<Vec<SignFormPickDto>>,
    /// `fz-link-v1`, `fz-email-otp-v1`, `fz-passkey-v1` ou `fz-icp-v1`.
    /// Vazio usa a dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<SignAuthPolicy>,
    /// O plano de lembretes do envelope. Ausente herda o dos
    /// ajustes, cortado ao prazo; presente, todo passo e o aviso têm de
    /// caber no prazo (`400` em `reminders.*`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reminders: Nullable<SignReminderPlanDto>,
    /// Quem cria declara que o documento não é dos tipos que o serviço não
    /// cobre. Sem isto o serviço recusa (`sign_scope_not_confirmed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_confirmed: Option<bool>,
    /// `true` envia na mesma chamada; `false` deixa em rascunho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send: Option<bool>,
    /// Quem pede a assinatura. Vazio usa o dos ajustes da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    /// Quem assina, na ordem, com o quadro do selo de cada um.
    pub signers: Vec<SignSignerInput>,
    /// Título do envelope. Vazio usa o nome do formulário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Um valor por parte e campo. Vazio na parte `own` usa o padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<SignFormValueDto>>,
    /// O cofre. Vazio é o cofre padrão da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
    /// `true` manda o convite e os lembretes só por e-mail.
    /// Por padrão saem também por WhatsApp a quem tem telefone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whatsapp_off: Option<bool>,
}

impl SignFromFormBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(signers: impl IntoIterator<Item = impl Into<SignSignerInput>>) -> Self {
        Self {
            signers: signers.into_iter().map(Into::into).collect(),
            document_name: None,
            expires_in_days: None,
            form_version: Nullable::Absent,
            mail_sender: None,
            message: None,
            order: None,
            origin_kind: None,
            origin_ref: None,
            party_signers: None,
            picks: None,
            policy: None,
            reminders: Nullable::Absent,
            scope_confirmed: None,
            send: None,
            sender_name: None,
            title: None,
            values: None,
            vault_id: None,
            whatsapp_off: None,
        }
    }

    /// Preenche `document_name`.
    #[must_use]
    #[inline]
    pub fn document_name(mut self, document_name: impl Into<String>) -> Self {
        self.document_name = Some(document_name.into());
        self
    }

    /// Preenche `expires_in_days`.
    #[must_use]
    #[inline]
    pub fn expires_in_days(mut self, expires_in_days: i32) -> Self {
        self.expires_in_days = Some(expires_in_days);
        self
    }

    /// Preenche `form_version`.
    #[must_use]
    #[inline]
    pub fn form_version(mut self, form_version: impl Into<Nullable<i32>>) -> Self {
        self.form_version = form_version.into();
        self
    }

    /// Preenche `mail_sender`.
    #[must_use]
    #[inline]
    pub fn mail_sender(mut self, mail_sender: SignMailSender) -> Self {
        self.mail_sender = Some(mail_sender);
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Preenche `order`.
    #[must_use]
    #[inline]
    pub fn order(mut self, order: SignSigningOrder) -> Self {
        self.order = Some(order);
        self
    }

    /// Preenche `origin_kind`.
    #[must_use]
    #[inline]
    pub fn origin_kind(mut self, origin_kind: impl Into<String>) -> Self {
        self.origin_kind = Some(origin_kind.into());
        self
    }

    /// Preenche `origin_ref`.
    #[must_use]
    #[inline]
    pub fn origin_ref(mut self, origin_ref: impl Into<String>) -> Self {
        self.origin_ref = Some(origin_ref.into());
        self
    }

    /// Preenche `party_signers`.
    #[must_use]
    #[inline]
    pub fn party_signers(
        mut self,
        party_signers: impl IntoIterator<Item = impl Into<SignFormPartySignerDto>>,
    ) -> Self {
        self.party_signers = Some(party_signers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `picks`.
    #[must_use]
    #[inline]
    pub fn picks(mut self, picks: impl IntoIterator<Item = impl Into<SignFormPickDto>>) -> Self {
        self.picks = Some(picks.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `policy`.
    #[must_use]
    #[inline]
    pub fn policy(mut self, policy: SignAuthPolicy) -> Self {
        self.policy = Some(policy);
        self
    }

    /// Preenche `reminders`.
    #[must_use]
    #[inline]
    pub fn reminders(mut self, reminders: impl Into<Nullable<SignReminderPlanDto>>) -> Self {
        self.reminders = reminders.into();
        self
    }

    /// Preenche `scope_confirmed`.
    #[must_use]
    #[inline]
    pub fn scope_confirmed(mut self, scope_confirmed: bool) -> Self {
        self.scope_confirmed = Some(scope_confirmed);
        self
    }

    /// Preenche `send`.
    #[must_use]
    #[inline]
    pub fn send(mut self, send: bool) -> Self {
        self.send = Some(send);
        self
    }

    /// Preenche `sender_name`.
    #[must_use]
    #[inline]
    pub fn sender_name(mut self, sender_name: impl Into<String>) -> Self {
        self.sender_name = Some(sender_name.into());
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<SignFormValueDto>>) -> Self {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `vault_id`.
    #[must_use]
    #[inline]
    pub fn vault_id(mut self, vault_id: impl Into<String>) -> Self {
        self.vault_id = Some(vault_id.into());
        self
    }

    /// Preenche `whatsapp_off`.
    #[must_use]
    #[inline]
    pub fn whatsapp_off(mut self, whatsapp_off: bool) -> Self {
        self.whatsapp_off = Some(whatsapp_off);
        self
    }
}

/// Corpo de `POST /v1/sign/envelopes/from-template`: o envelope sem o PDF,
/// o modelo e os valores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignFromTemplateBody {
    /// Nome do arquivo. Vazio usa o nome do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_name: Option<String>,
    /// Dias até vencer, de 1 a 90. Zero usa o dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i32>,
    /// Por qual e-mail saem convite, lembrete, código e cópia final:
    /// `platform` (o SMTP da organização se houver, senão o da Ferrazio) ou
    /// `own` (só o remetente da organização no
    /// Mailer). Vazio usa o dos ajustes. `own` sem remetente cadastrado é
    /// `412` com `sign_mail_sender_not_configured`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_sender: Option<SignMailSender>,
    /// Mensagem que vai no convite. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// `parallel` (padrão) ou `sequential`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<SignSigningOrder>,
    /// Módulo que pediu a assinatura (`hr`, `sales`). Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_kind: Option<String>,
    /// Registro de origem naquele módulo. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_ref: Option<String>,
    /// `fz-link-v1`, `fz-email-otp-v1`, `fz-passkey-v1` ou `fz-icp-v1`.
    /// Vazio usa a dos ajustes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<SignAuthPolicy>,
    /// O plano de lembretes do envelope. Ausente herda o dos
    /// ajustes, cortado ao prazo; presente, todo passo e o aviso têm de
    /// caber no prazo (`400` em `reminders.*`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reminders: Nullable<SignReminderPlanDto>,
    /// Quem cria declara que o documento não é dos tipos que o serviço não
    /// cobre. Sem isto o serviço recusa (`sign_scope_not_confirmed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_confirmed: Option<bool>,
    /// `true` envia na mesma chamada; `false` deixa em rascunho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send: Option<bool>,
    /// Quem pede a assinatura. Vazio usa o dos ajustes da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    /// Quem assina, na ordem. O quadro do selo de quem não trouxe um vai na
    /// vaga de assinatura da pessoa, no fim do documento.
    pub signers: Vec<SignSignerInput>,
    /// O modelo (Snowflake).
    pub template_id: String,
    /// A versão que a pessoa viu. Outra em vigor é `409` com
    /// `sign_template_changed`. Ausente aceita a versão em vigor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub template_version: Nullable<i32>,
    /// Título do envelope. Vazio usa o título preenchido do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Valor de cada campo, pela chave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, String>>,
    /// O cofre. Vazio é o cofre padrão da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
    /// `true` manda o convite e os lembretes só por e-mail.
    /// Por padrão saem também por WhatsApp a quem tem telefone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whatsapp_off: Option<bool>,
}

impl SignFromTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        signers: impl IntoIterator<Item = impl Into<SignSignerInput>>,
        template_id: impl Into<String>,
    ) -> Self {
        Self {
            signers: signers.into_iter().map(Into::into).collect(),
            template_id: template_id.into(),
            document_name: None,
            expires_in_days: None,
            mail_sender: None,
            message: None,
            order: None,
            origin_kind: None,
            origin_ref: None,
            policy: None,
            reminders: Nullable::Absent,
            scope_confirmed: None,
            send: None,
            sender_name: None,
            template_version: Nullable::Absent,
            title: None,
            values: None,
            vault_id: None,
            whatsapp_off: None,
        }
    }

    /// Preenche `document_name`.
    #[must_use]
    #[inline]
    pub fn document_name(mut self, document_name: impl Into<String>) -> Self {
        self.document_name = Some(document_name.into());
        self
    }

    /// Preenche `expires_in_days`.
    #[must_use]
    #[inline]
    pub fn expires_in_days(mut self, expires_in_days: i32) -> Self {
        self.expires_in_days = Some(expires_in_days);
        self
    }

    /// Preenche `mail_sender`.
    #[must_use]
    #[inline]
    pub fn mail_sender(mut self, mail_sender: SignMailSender) -> Self {
        self.mail_sender = Some(mail_sender);
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Preenche `order`.
    #[must_use]
    #[inline]
    pub fn order(mut self, order: SignSigningOrder) -> Self {
        self.order = Some(order);
        self
    }

    /// Preenche `origin_kind`.
    #[must_use]
    #[inline]
    pub fn origin_kind(mut self, origin_kind: impl Into<String>) -> Self {
        self.origin_kind = Some(origin_kind.into());
        self
    }

    /// Preenche `origin_ref`.
    #[must_use]
    #[inline]
    pub fn origin_ref(mut self, origin_ref: impl Into<String>) -> Self {
        self.origin_ref = Some(origin_ref.into());
        self
    }

    /// Preenche `policy`.
    #[must_use]
    #[inline]
    pub fn policy(mut self, policy: SignAuthPolicy) -> Self {
        self.policy = Some(policy);
        self
    }

    /// Preenche `reminders`.
    #[must_use]
    #[inline]
    pub fn reminders(mut self, reminders: impl Into<Nullable<SignReminderPlanDto>>) -> Self {
        self.reminders = reminders.into();
        self
    }

    /// Preenche `scope_confirmed`.
    #[must_use]
    #[inline]
    pub fn scope_confirmed(mut self, scope_confirmed: bool) -> Self {
        self.scope_confirmed = Some(scope_confirmed);
        self
    }

    /// Preenche `send`.
    #[must_use]
    #[inline]
    pub fn send(mut self, send: bool) -> Self {
        self.send = Some(send);
        self
    }

    /// Preenche `sender_name`.
    #[must_use]
    #[inline]
    pub fn sender_name(mut self, sender_name: impl Into<String>) -> Self {
        self.sender_name = Some(sender_name.into());
        self
    }

    /// Preenche `template_version`.
    #[must_use]
    #[inline]
    pub fn template_version(mut self, template_version: impl Into<Nullable<i32>>) -> Self {
        self.template_version = template_version.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: BTreeMap<String, String>) -> Self {
        self.values = Some(values);
        self
    }

    /// Preenche `vault_id`.
    #[must_use]
    #[inline]
    pub fn vault_id(mut self, vault_id: impl Into<String>) -> Self {
        self.vault_id = Some(vault_id.into());
        self
    }

    /// Preenche `whatsapp_off`.
    #[must_use]
    #[inline]
    pub fn whatsapp_off(mut self, whatsapp_off: bool) -> Self {
        self.whatsapp_off = Some(whatsapp_off);
        self
    }
}

/// O pareamento com o agente local aberto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpAgentBegunDto {
    /// O código que a pessoa digita no agente (`XXXX-XXXX-XXXX`).
    pub code: String,
    /// Quanto tempo o código serve para o agente entrar.
    pub code_expires_in_seconds: i32,
    /// Quanto tempo o pareamento vive.
    pub expires_in_seconds: i32,
    /// O pareamento, a mandar em `status` e `request`.
    pub pairing_id: String,
}

/// Um certificado que o agente ofereceu, com o que a pessoa precisa para
/// escolher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpAgentCertificateDto {
    /// O certificado, em DER, em base64: vai em `certificate` ao preparar.
    pub certificate: String,
    /// As ACs que vieram com ele, em DER, em base64: vão em `chain`.
    pub chain: Vec<String>,
    /// O CPF, mascarado.
    pub cpf_masked: String,
    /// `e-cpf` ou `e-cnpj`.
    pub holder: SignIcpHolder,
    /// A AC que emitiu.
    pub issuer: String,
    /// O nome que o certificado afirma.
    pub name: String,
    /// Fim da validade, RFC 3339.
    pub not_after: String,
}

/// Corpo de `POST /v1/sign/public/invite/icp/agent/request`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpAgentRequestBody {
    /// O `pairing_id` que a abertura devolveu.
    pub pairing_id: String,
    /// A preparação feita com um dos certificados que o agente ofereceu.
    pub preparation_id: String,
}

impl SignIcpAgentRequestBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(pairing_id: impl Into<String>, preparation_id: impl Into<String>) -> Self {
        Self {
            pairing_id: pairing_id.into(),
            preparation_id: preparation_id.into(),
        }
    }
}

/// O pareamento como a página acompanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpAgentStateDto {
    /// O que o agente diz de si, depois de entrar.
    pub agent: String,
    /// Os certificados oferecidos.
    pub certificates: Vec<SignIcpAgentCertificateDto>,
    /// Quanto tempo resta ao pareamento.
    pub expires_in_seconds: i32,
    /// A preparação cuja assinatura foi pedida.
    pub preparation_id: String,
    /// A assinatura em base64, no passo `signed`: vai em `icp.signature`
    /// ao assinar.
    pub signature: String,
    /// `waiting`, `paired`, `requested`, `signed` ou `closed`.
    pub state: SignIcpAgentStep,
}

/// Corpo de `POST /v1/sign/public/invite/icp/agent/status`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpAgentStatusBody {
    /// O `pairing_id` que a abertura devolveu.
    pub pairing_id: String,
}

impl SignIcpAgentStatusBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(pairing_id: impl Into<String>) -> Self {
        Self {
            pairing_id: pairing_id.into(),
        }
    }
}

string_enum! {
    /// Passo do pareamento com o agente local da ICP-Brasil: só documenta os valores, o fio é texto.
    pub enum SignIcpAgentStep {
        Waiting = "waiting",
        Paired = "paired",
        Requested = "requested",
        Signed = "signed",
        Closed = "closed",
    }
}

string_enum! {
    /// Como a chave do certificado ICP-Brasil assina: só documenta os valores, o fio é texto.
    pub enum SignIcpAlgorithm {
        RsaPkcs1Sha256 = "rsa-pkcs1-sha256",
        EcdsaP256Sha256 = "ecdsa-p256-sha256",
    }
}

string_enum! {
    /// Titular do certificado ICP-Brasil: só documenta os valores, o fio é texto.
    pub enum SignIcpHolder {
        ECpf = "e-cpf",
        ECnpj = "e-cnpj",
    }
}

/// Corpo de `POST /v1/sign/public/invite/icp/prepare`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpPrepareBody {
    /// O certificado de quem assina, em DER, em base64.
    pub certificate: String,
    /// As ACs que o navegador tem (do PFX), em DER, em base64, em qualquer
    /// ordem. Até seis; as que faltarem o serviço completa pelas que conhece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<String>>,
    /// Opcional: onde a pessoa confirmou o próprio selo. Na ICP-Brasil o selo
    /// é a aparência do campo de assinatura, e o lugar se decide aqui.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub stamp: Nullable<SignStampDto>,
}

impl SignIcpPrepareBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(certificate: impl Into<String>) -> Self {
        Self {
            certificate: certificate.into(),
            chain: None,
            stamp: Nullable::Absent,
        }
    }

    /// Preenche `chain`.
    #[must_use]
    #[inline]
    pub fn chain(mut self, chain: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.chain = Some(chain.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `stamp`.
    #[must_use]
    #[inline]
    pub fn stamp(mut self, stamp: impl Into<Nullable<SignStampDto>>) -> Self {
        self.stamp = stamp.into();
        self
    }
}

/// A preparação da assinatura ICP-Brasil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpPreparedDto {
    /// `rsa-pkcs1-sha256` ou `ecdsa-p256-sha256`.
    pub algorithm: SignIcpAlgorithm,
    /// O CPF do certificado, mascarado.
    pub cpf_masked: String,
    /// Quanto tempo a preparação vale.
    pub expires_in_seconds: i32,
    /// `e-cpf` ou `e-cnpj`.
    pub holder: SignIcpHolder,
    /// A AC que emitiu o certificado.
    pub issuer: String,
    /// O nome que o certificado afirma (o responsável, no e-CNPJ).
    pub name: String,
    /// A devolver em `icp.preparation_id` ao assinar.
    pub preparation_id: String,
    /// O SET dos atributos assinados, em DER, em base64: é o que a chave
    /// privada assina.
    pub signed_attrs: String,
}

/// A assinatura ICP-Brasil ao assinar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignIcpSignatureDto {
    /// O `preparation_id` que a preparação devolveu.
    pub preparation_id: String,
    /// A assinatura dos `signed_attrs` em base64: PKCS#1 v1.5 com SHA-256
    /// (RSA) ou ECDSA P-256 com SHA-256 em DER, conforme o `algorithm`.
    pub signature: String,
}

impl SignIcpSignatureDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(preparation_id: impl Into<String>, signature: impl Into<String>) -> Self {
        Self {
            preparation_id: preparation_id.into(),
            signature: signature.into(),
        }
    }
}

/// Um documento importado: o contrato assinado fora da Ferrazio, guardado
/// num cofre. Partes, data e observação são o que quem importou declarou; o
/// que a plataforma garante é que o arquivo é o mesmo desde a entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignImportDto {
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem importou (`user:<id>`).
    pub created_by: String,
    /// Nome do arquivo.
    pub document_name: String,
    /// SHA-256 gravado na entrada (hex), conferido a cada download.
    pub document_sha256: String,
    /// Bytes.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// ID (Snowflake).
    pub id: String,
    /// Observação.
    pub note: String,
    /// Páginas.
    pub pages: i32,
    /// As partes.
    pub parties: Vec<SignImportPartyDto>,
    /// O dia da assinatura (`AAAA-MM-DD`). `null`: não informado.
    pub signed_on: Option<NaiveDate>,
    /// Título.
    pub title: String,
    /// O cofre em que mora.
    pub vault_id: String,
}

/// O campo `meta` do multipart de `POST /v1/sign/imports`: tudo do documento
/// importado menos os bytes do PDF.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignImportMeta {
    /// Tamanho do PDF em bytes, como o cliente o tem.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// Observação, até 1000 caracteres. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// As partes, até 20, sem repetir o mesmo CPF ou CNPJ. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parties: Option<Vec<SignImportPartyInput>>,
    /// O dia em que foi assinado (`AAAA-MM-DD`), nunca depois de hoje.
    /// Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed_on: Option<String>,
    /// Título, como aparece na lista do cofre.
    pub title: String,
    /// O cofre. Vazio é o cofre padrão da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
}

impl SignImportMeta {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(document_size: i64, title: impl Into<String>) -> Self {
        Self {
            document_size,
            title: title.into(),
            note: None,
            parties: None,
            signed_on: None,
            vault_id: None,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Preenche `parties`.
    #[must_use]
    #[inline]
    pub fn parties(
        mut self,
        parties: impl IntoIterator<Item = impl Into<SignImportPartyInput>>,
    ) -> Self {
        self.parties = Some(parties.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `signed_on`.
    #[must_use]
    #[inline]
    pub fn signed_on(mut self, signed_on: impl Into<String>) -> Self {
        self.signed_on = Some(signed_on.into());
        self
    }

    /// Preenche `vault_id`.
    #[must_use]
    #[inline]
    pub fn vault_id(mut self, vault_id: impl Into<String>) -> Self {
        self.vault_id = Some(vault_id.into());
        self
    }
}

/// Uma parte de um documento importado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignImportPartyDto {
    /// CPF ou CNPJ só com os caracteres que contam. Vazio: não informado.
    pub document: String,
    /// Nome.
    pub name: String,
}

/// Uma parte de um documento importado, como quem importa declara.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignImportPartyInput {
    /// CPF ou CNPJ, com ou sem máscara. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// Nome da pessoa ou da empresa.
    pub name: String,
}

impl SignImportPartyInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            document: None,
        }
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<String>) -> Self {
        self.document = Some(document.into());
        self
    }
}

/// Uma página de documentos importados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignImportsPageDto {
    /// Os documentos da página.
    pub imports: Vec<SignImportDto>,
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SignImportsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignImportsPageDto {
    type Item = SignImportDto;
    fn into_items(self) -> Vec<SignImportDto> {
        self.imports
    }
}

/// O que o signatário vê ao abrir o link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignInviteDto {
    /// `true` quando esta pessoa pode assinar agora.
    pub can_sign: bool,
    /// `true` quando o documento completo (o assinado com o certificado no
    /// fim) já pode ser baixado por este link (`?complete=true`).
    pub complete_ready: bool,
    /// `true` quando o remetente informou o CPF esperado.
    pub cpf_expected: bool,
    /// Nome do arquivo.
    pub document_name: String,
    /// SHA-256 do PDF, em hex.
    pub document_sha256: String,
    /// Tamanho do PDF em bytes.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// O e-mail que recebe o código, mascarado (`a***@dominio.com`).
    pub email_masked: String,
    /// Id do envelope (Snowflake).
    pub envelope_id: String,
    /// Estado do envelope.
    pub envelope_status: SignEnvelopeStatus,
    /// Vencimento (RFC 3339).
    pub expires_at: Option<DateTime<Utc>>,
    /// Os campos que esta pessoa preenche ao assinar. Os
    /// valores vão em `fields` no `POST /v1/sign/public/invite/sign`; com um
    /// obrigatório sem valor, assinar responde `sign_fields_pending`.
    pub fields: Vec<SignSignerFieldDto>,
    /// As rubricas desta pessoa. Com alguma pendente, assinar
    /// responde `sign_marks_pending`: aceite todas juntas
    /// (`POST /v1/sign/public/invite/marks` com `group: "initials"`).
    pub marks: Vec<SignMarkDto>,
    /// Mensagem do remetente.
    pub message: String,
    /// Nome com que a organização que enviou está cadastrada. Vem do cadastro,
    /// não do pedido, e aparece ao lado de `sender_name`. Vazio em envelope
    /// criado antes de o nome ser guardado.
    pub organization_name: String,
    /// `true` quando o pacote já pode ser baixado por este link.
    pub package_ready: bool,
    /// Os outros signatários.
    pub peers: Vec<SignInvitePeerDto>,
    /// Política de autenticação do envelope.
    pub policy: SignAuthPolicy,
    /// `true` quando a política pede o código e o CPF.
    pub requires_code: bool,
    /// `true` quando a política pede o certificado ICP-Brasil do signatário
    /// (`fz-icp-v1`): a página prepara em `.../icp/prepare` e assina com a
    /// chave do certificado.
    pub requires_icp: bool,
    /// `true` quando a política pede a passkey da conta do e-mail
    /// (`fz-passkey-v1`).
    pub requires_passkey: bool,
    /// Quem pede a assinatura.
    pub sender_name: String,
    /// Quando esta pessoa assinou (RFC 3339). `null` se ainda não.
    pub signed_at: Option<DateTime<Utc>>,
    /// `true` quando o documento assinado já pode ser baixado por este link
    /// (`GET /v1/sign/public/invite/document?signed=true`).
    pub signed_ready: bool,
    /// Nome do signatário dono deste link.
    pub signer_name: String,
    /// Papel dele.
    pub signer_role: SignSignerRole,
    /// `pending`, `signed` ou `declined`.
    pub signer_status: SignSignerStatus,
    /// Onde o selo desta pessoa aparece, quando quem enviou posicionou.
    pub stamp: Option<SignStampDto>,
    /// Texto do termo.
    pub terms_text: String,
    /// Versão do termo que a pessoa aceita ao assinar.
    pub terms_version: String,
    /// Título.
    pub title: String,
    /// Código do verificador.
    pub verify_code: String,
}

/// Outro signatário do mesmo envelope, como a página do convite o mostra: sem
/// e-mail nem CPF.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignInvitePeerDto {
    /// Nome.
    pub name: String,
    /// Papel.
    pub role: SignSignerRole,
    /// `pending`, `signed` ou `declined`.
    pub status: SignSignerStatus,
}

/// Corpo de `POST /v1/sign/public/mail/opened`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignMailOpenBody {
    /// A marca da imagem do e-mail (64 hex). Não abre o convite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<String>,
}

impl SignMailOpenBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { mark: None }
    }

    /// Preenche `mark`.
    #[must_use]
    #[inline]
    pub fn mark(mut self, mark: impl Into<String>) -> Self {
        self.mark = Some(mark.into());
        self
    }
}

string_enum! {
    /// Remetente dos e-mails do envelope: só documenta os valores, o fio é texto.
    pub enum SignMailSender {
        Platform = "platform",
        Own = "own",
    }
}

/// Um quadro extra de quem assina, com o aceite quando houve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignMarkDto {
    /// Quando a pessoa aceitou (RFC 3339). `null` enquanto não.
    pub accepted_at: Option<DateTime<Utc>>,
    /// `initials` (todas as rubricas) ou, só em aceite gravado antes de
    /// 15/10/2026, `each`, `signatures` ou `all`. Vazio enquanto não.
    pub accepted_mode: String,
    /// Onde fica.
    pub r#box: Option<SignStampDto>,
    /// `initials`, ou `signature` em quadro gravado antes de 15/10/2026.
    pub kind: SignStoredMarkKind,
    /// Número na pessoa, a partir de 1.
    pub number: i32,
}

/// Um quadro extra de quem assina, como quem cria o informa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignMarkInputDto {
    /// O quadro, nas mesmas regras do selo.
    pub r#box: SignStampDto,
    /// `initials` (rubrica), o único tipo.
    pub kind: SignMarkKind,
}

impl SignMarkInputDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(r#box: SignStampDto, kind: SignMarkKind) -> Self {
        Self { r#box, kind }
    }
}

string_enum! {
    /// O tipo de um quadro extra. Só a rubrica: a assinatura extra saiu em
    /// 15/10/2026 (uma assinatura por pessoa).
    pub enum SignMarkKind {
        Initials = "initials",
    }
}

string_enum! {
    /// O grupo de quadros aceito num clique só. Só as rubricas: a assinatura
    /// extra, que se aceitava uma a uma ou em grupo, saiu em 15/10/2026.
    pub enum SignMarksGroup {
        Initials = "initials",
    }
}

/// Corpo de `POST /v1/sign/envelopes/{id}/move`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignMoveBody {
    /// O cofre de destino (Snowflake).
    pub vault_id: String,
}

impl SignMoveBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(vault_id: impl Into<String>) -> Self {
        Self {
            vault_id: vault_id.into(),
        }
    }
}

/// Uma página do documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignPageDto {
    /// Altura como aparece, em pontos.
    pub height: f64,
    /// A imagem, só nas páginas do intervalo pedido.
    pub image: Option<SignPageImageDto>,
    /// Número da página (base 1).
    pub page: i32,
    /// Largura como aparece (girada pelo `Rotate`), em pontos.
    pub width: f64,
}

/// A imagem de uma página.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignPageImageDto {
    /// `image/png`.
    pub content_type: String,
    /// Os bytes da imagem, em base64.
    pub data: String,
    /// Altura em pixels.
    pub height_px: i32,
    /// Largura em pixels (o lado maior tem até 1024).
    pub width_px: i32,
}

/// Resposta de `POST /v1/sign/pages`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignPagesDto {
    /// Total de páginas do documento.
    pub page_count: i32,
    /// Todas as páginas, na ordem, com tamanho; imagem só nas pedidas.
    pub pages: Vec<SignPageDto>,
}

/// Campo `meta` de `POST /v1/sign/pages`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignPagesMeta {
    /// Tamanho do PDF no campo `file`, em bytes. Com `template_id`, `0` (e o
    /// `file` vazio).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub document_size: Option<i64>,
    /// Primeira página com imagem (base 1). Padrão 1.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub first_page: Nullable<i32>,
    /// Quantas páginas desenhar a partir de `first_page`, até 10. Padrão 10.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub page_limit: Nullable<i32>,
    /// Com `template_id`: quem ganha vaga de assinatura, na ordem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signers: Option<Vec<SignPreviewSignerDto>>,
    /// Desenhar o PDF que este modelo gera, em vez do `file`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub template_id: Nullable<String>,
    /// Com `template_id`: o valor de cada campo, pela chave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, String>>,
}

impl SignPagesMeta {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            document_size: None,
            first_page: Nullable::Absent,
            page_limit: Nullable::Absent,
            signers: None,
            template_id: Nullable::Absent,
            values: None,
        }
    }

    /// Preenche `document_size`.
    #[must_use]
    #[inline]
    pub fn document_size(mut self, document_size: i64) -> Self {
        self.document_size = Some(document_size);
        self
    }

    /// Preenche `first_page`.
    #[must_use]
    #[inline]
    pub fn first_page(mut self, first_page: impl Into<Nullable<i32>>) -> Self {
        self.first_page = first_page.into();
        self
    }

    /// Preenche `page_limit`.
    #[must_use]
    #[inline]
    pub fn page_limit(mut self, page_limit: impl Into<Nullable<i32>>) -> Self {
        self.page_limit = page_limit.into();
        self
    }

    /// Preenche `signers`.
    #[must_use]
    #[inline]
    pub fn signers(
        mut self,
        signers: impl IntoIterator<Item = impl Into<SignPreviewSignerDto>>,
    ) -> Self {
        self.signers = Some(signers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `template_id`.
    #[must_use]
    #[inline]
    pub fn template_id(mut self, template_id: impl Into<Nullable<String>>) -> Self {
        self.template_id = template_id.into();
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: BTreeMap<String, String>) -> Self {
        self.values = Some(values);
        self
    }
}

/// A asserção da passkey ao assinar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignPasskeyAssertionDto {
    /// O `ceremony_id` que a abertura devolveu.
    pub ceremony_id: String,
    /// O `PublicKeyCredential` de `navigator.credentials.get`, em JSON
    /// (`toJSON`), com os campos binários em base64url.
    pub credential: Map<String, Value>,
    /// O `nonce` que a abertura devolveu (64 caracteres hex).
    pub nonce: String,
}

impl SignPasskeyAssertionDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        ceremony_id: impl Into<String>,
        credential: Map<String, Value>,
        nonce: impl Into<String>,
    ) -> Self {
        Self {
            ceremony_id: ceremony_id.into(),
            credential,
            nonce: nonce.into(),
        }
    }
}

/// Resposta da abertura da cerimônia de passkey.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignPasskeyStartedDto {
    /// A cerimônia, a devolver ao assinar.
    pub ceremony_id: String,
    /// O sorteio do desafio, a devolver ao assinar.
    pub nonce: String,
    /// As opções para `navigator.credentials.get` (`publicKey`), com os
    /// campos binários em base64url.
    pub options: Map<String, Value>,
}

/// Uma pessoa na prévia: só nome e papel contam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignPreviewSignerDto {
    /// Nome. Vazio vira "Signatário N".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `signer` (padrão), `witness`, `approver` ou `copy` (não ganha vaga).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<SignSignerRole>,
}

impl SignPreviewSignerDto {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            name: None,
            role: None,
        }
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `role`.
    #[must_use]
    #[inline]
    pub fn role(mut self, role: SignSignerRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// Um documento recebido de outra organização: a cópia de
/// leitura do envelope de quem enviou, vista por quem assinou nesta
/// organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignReceivedDto {
    /// O documento completo (o assinado com o certificado no fim) pode ser
    /// baixado (`?complete=true`).
    pub complete_ready: bool,
    /// Quando o envelope foi concluído (RFC 3339).
    pub completed_at: Option<DateTime<Utc>>,
    /// Nome do PDF original.
    pub document_name: String,
    /// SHA-256 do PDF original, em hex.
    pub document_sha256: String,
    /// Tamanho do PDF original, em bytes.
    #[serde(with = "crate::wire::exact")]
    pub document_size: i64,
    /// Id do envelope de quem enviou.
    pub envelope_id: String,
    /// Estado do envelope (`completed`).
    pub envelope_status: SignEnvelopeStatus,
    /// Id da cópia (Snowflake). É o id das rotas `/v1/sign/received/{id}`.
    pub id: String,
    /// Quando a cópia foi guardada (RFC 3339).
    pub kept_at: DateTime<Utc>,
    /// Quem guardou (`user:<id>`).
    pub kept_by: String,
    /// Nome com que a organização que enviou está cadastrada.
    pub organization_name: String,
    /// O pacote de evidências já pode ser baixado.
    pub package_ready: bool,
    /// Os outros participantes, sem e-mail nem CPF.
    pub peers: Vec<SignInvitePeerDto>,
    /// Política de autenticação de quem assinou.
    pub policy: SignAuthPolicy,
    /// Quem pediu a assinatura.
    pub sender_name: String,
    /// Quando ela assinou (RFC 3339; `null` para quem só recebeu cópia).
    pub signed_at: Option<DateTime<Utc>>,
    /// O documento assinado (com os selos visuais) pode ser baixado.
    pub signed_ready: bool,
    /// O e-mail do convite dessa pessoa.
    pub signer_email: String,
    /// Quem desta organização assinou.
    pub signer_name: String,
    /// O papel dela.
    pub signer_role: SignSignerRole,
    /// O estado dela.
    pub signer_status: SignSignerStatus,
    /// Título.
    pub title: String,
    /// O cofre. Vazio é o cofre padrão da organização.
    pub vault_id: String,
    /// Código do verificador público.
    pub verify_code: String,
}

/// Página de documentos recebidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignReceivedPageDto {
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
    /// As cópias da página, da mais nova para a mais antiga.
    pub received: Vec<SignReceivedDto>,
}

impl crate::Page for SignReceivedPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignReceivedPageDto {
    type Item = SignReceivedDto;
    fn into_items(self) -> Vec<SignReceivedDto> {
        self.received
    }
}

string_enum! {
    /// Que lembrete automático sai a seguir: só documenta os
    /// valores, o fio é texto.
    pub enum SignReminderKind {
        Step = "step",
        Deadline = "deadline",
    }
}

/// O plano dos lembretes automáticos de um envelope. O
/// envelope congela o plano ao nascer: mudar os ajustes não mexe em envelope
/// já criado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignReminderPlanDto {
    /// Horas antes do vencimento em que sai o aviso de que o prazo está
    /// acabando, para quem ainda não assinou (abrir não o cancela). Zero
    /// desliga.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_deadline_hours: Option<i32>,
    /// Horas depois do convite (ou da prorrogação) em que o convite sai de
    /// novo para quem não abriu: até 5, em ordem crescente, de 1 a 2160.
    /// Vazio desliga o reenvio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<Vec<i32>>,
}

impl SignReminderPlanDto {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            before_deadline_hours: None,
            hours: None,
        }
    }

    /// Preenche `before_deadline_hours`.
    #[must_use]
    #[inline]
    pub fn before_deadline_hours(mut self, before_deadline_hours: i32) -> Self {
        self.before_deadline_hours = Some(before_deadline_hours);
        self
    }

    /// Preenche `hours`.
    #[must_use]
    #[inline]
    pub fn hours(mut self, hours: impl IntoIterator<Item = impl Into<i32>>) -> Self {
        self.hours = Some(hours.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma chave de selo, em forma de JWK (`OKP`, `Ed25519`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSealKeyDto {
    /// Quando a declaração foi feita (RFC 3339). `null` junto com
    /// `compromised_at`.
    pub compromise_declared_at: Option<DateTime<Utc>>,
    /// A partir de quando a chave foi declarada comprometida (RFC 3339).
    /// `null` nas chaves de `keys`; preenchido nas de `compromised`.
    pub compromised_at: Option<DateTime<Utc>>,
    /// Quando a chave passou a selar (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Sempre `Ed25519`.
    pub crv: String,
    /// SHA-256 da chave pública, em hex.
    pub fingerprint: String,
    /// Identificador da chave, o mesmo do manifesto.
    pub kid: String,
    /// Sempre `OKP`.
    pub kty: String,
    /// Quando foi aposentada (RFC 3339). `null` na chave que sela agora.
    pub retired_at: Option<DateTime<Utc>>,
    /// A chave pública: 32 bytes em base64url sem preenchimento.
    pub x: String,
}

/// As chaves de selo, em forma de JWKS.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSealKeysDto {
    /// As chaves declaradas comprometidas. Ficam fora de `keys` de propósito:
    /// quem lê só `keys` deixa de confiar nelas sem conhecer este campo. Um
    /// pacote selado por uma delas não prova a origem sozinho; quem responde
    /// por ele é o verificador por código.
    pub compromised: Vec<SignSealKeyDto>,
    /// As chaves em que se confia, inclusive as aposentadas: um pacote antigo
    /// confere contra a chave que o selou.
    pub keys: Vec<SignSealKeyDto>,
}

/// Ajustes do Assinador da organização (`PUT /v1/sign/settings`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSettingsBody {
    /// Dias até o envelope vencer, de 1 a 90.
    pub default_expiry_days: i32,
    /// Política que vale quando o envelope não escolhe: `fz-link-v1`,
    /// `fz-email-otp-v1`, `fz-passkey-v1` ou `fz-icp-v1`.
    pub default_policy: SignAuthPolicy,
    /// Remetente padrão dos e-mails do envelope novo: `platform` (o da
    /// Ferrazio, padrão quando vazio) ou `own` (o da organização no Mailer).
    /// `own` sem remetente cadastrado é `412` com
    /// `sign_mail_sender_not_configured`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_sender: Option<SignMailSender>,
    /// O plano de lembretes que o envelope novo herda.
    /// Ausente volta ao padrão: 3, 12 e 23 horas, aviso 24 horas antes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reminders: Nullable<SignReminderPlanDto>,
    /// Anos de guarda do envelope concluído, de 1 a 20.
    pub retention_years: i32,
    /// Nome de quem envia, como aparece no convite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
}

impl SignSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        default_expiry_days: i32,
        default_policy: SignAuthPolicy,
        retention_years: i32,
    ) -> Self {
        Self {
            default_expiry_days,
            default_policy,
            retention_years,
            mail_sender: None,
            reminders: Nullable::Absent,
            sender_name: None,
        }
    }

    /// Preenche `mail_sender`.
    #[must_use]
    #[inline]
    pub fn mail_sender(mut self, mail_sender: SignMailSender) -> Self {
        self.mail_sender = Some(mail_sender);
        self
    }

    /// Preenche `reminders`.
    #[must_use]
    #[inline]
    pub fn reminders(mut self, reminders: impl Into<Nullable<SignReminderPlanDto>>) -> Self {
        self.reminders = reminders.into();
        self
    }

    /// Preenche `sender_name`.
    #[must_use]
    #[inline]
    pub fn sender_name(mut self, sender_name: impl Into<String>) -> Self {
        self.sender_name = Some(sender_name.into());
        self
    }
}

/// Ajustes do Assinador da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSettingsDto {
    /// Dias até vencer, por padrão.
    pub default_expiry_days: i32,
    /// Política padrão.
    pub default_policy: SignAuthPolicy,
    /// Remetente padrão dos e-mails: `platform` ou `own`.
    pub mail_sender: SignMailSender,
    /// O plano de lembretes que o envelope novo herda.
    pub reminders: SignReminderPlanDto,
    /// Anos de guarda do envelope concluído.
    pub retention_years: i32,
    /// Nome de quem envia.
    pub sender_name: String,
}

/// Corpo de `POST /v1/sign/public/invite/sign`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSignatureBody {
    /// Aceite do termo de assinatura. Sem ele o serviço recusa
    /// (`sign_terms_not_accepted`).
    pub accept_terms: bool,
    /// O código de 6 dígitos recebido por e-mail, na política com código.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// CPF de quem assina. Exigido na política com código.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpf: Option<String>,
    /// Os valores dos campos desta pessoa, um por `number`
    /// de `fields` do convite. Opcional em branco pode faltar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<SignFieldValueDto>>,
    /// Na política ICP-Brasil: a preparação aberta em
    /// `POST /v1/sign/public/invite/icp/prepare` e a assinatura que a chave
    /// do certificado fez dos `signed_attrs`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icp: Nullable<SignIcpSignatureDto>,
    /// O nome que a pessoa digita ao assinar.
    pub name: String,
    /// Na política com passkey: a cerimônia aberta em
    /// `POST /v1/sign/public/invite/passkey` e a asserção do navegador.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub passkey: Nullable<SignPasskeyAssertionDto>,
    /// Opcional: onde a pessoa confirmou o próprio selo, quando quem enviou
    /// posicionou um. Ausente ou igual ao sugerido mantém o sugerido; outro
    /// lugar vale no documento assinado e entra na evidência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub stamp: Nullable<SignStampDto>,
    /// Versão do termo que a página mostrou.
    pub terms_version: String,
}

impl SignSignatureBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        accept_terms: bool,
        name: impl Into<String>,
        terms_version: impl Into<String>,
    ) -> Self {
        Self {
            accept_terms,
            name: name.into(),
            terms_version: terms_version.into(),
            code: None,
            cpf: None,
            fields: None,
            icp: Nullable::Absent,
            passkey: Nullable::Absent,
            stamp: Nullable::Absent,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Preenche `cpf`.
    #[must_use]
    #[inline]
    pub fn cpf(mut self, cpf: impl Into<String>) -> Self {
        self.cpf = Some(cpf.into());
        self
    }

    /// Preenche `fields`.
    #[must_use]
    #[inline]
    pub fn fields(
        mut self,
        fields: impl IntoIterator<Item = impl Into<SignFieldValueDto>>,
    ) -> Self {
        self.fields = Some(fields.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `icp`.
    #[must_use]
    #[inline]
    pub fn icp(mut self, icp: impl Into<Nullable<SignIcpSignatureDto>>) -> Self {
        self.icp = icp.into();
        self
    }

    /// Preenche `passkey`.
    #[must_use]
    #[inline]
    pub fn passkey(mut self, passkey: impl Into<Nullable<SignPasskeyAssertionDto>>) -> Self {
        self.passkey = passkey.into();
        self
    }

    /// Preenche `stamp`.
    #[must_use]
    #[inline]
    pub fn stamp(mut self, stamp: impl Into<Nullable<SignStampDto>>) -> Self {
        self.stamp = stamp.into();
        self
    }
}

/// Um signatário do envelope, como o remetente o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSignerDto {
    /// Quantos passos do plano de lembretes já saíram (até 5).
    pub auto_reminders: i32,
    /// `true` quando é a vez desta pessoa.
    pub can_sign_now: bool,
    /// Quando o link de cópia em vigor saiu (RFC 3339): no selo, ou na última
    /// reemissão. `null` enquanto o envelope não foi selado.
    pub copy_issued_at: Option<DateTime<Utc>>,
    /// Quantas vezes quem enviou reemitiu a cópia.
    pub copy_reissues: i32,
    /// CPF mascarado de quem assinou (`***.982.247-**`). Vazio antes disso.
    pub cpf_masked: String,
    /// O vencimento para o qual o aviso de prazo já saiu (RFC 3339). `null`
    /// quando não saiu para nenhum.
    pub deadline_reminder_for: Option<DateTime<Utc>>,
    /// O motivo da recusa, quando houve.
    pub decline_reason: String,
    /// Quando recusou (RFC 3339). `null` se não recusou.
    pub declined_at: Option<DateTime<Utc>>,
    /// E-mail que recebe o convite.
    pub email: String,
    /// Quando a imagem de um e-mail desta pessoa carregou pela primeira vez
    /// (RFC 3339). Indício, não prova: há cliente de e-mail
    /// que baixa a imagem sozinho. `null` quando nenhuma carregou.
    pub email_opened_at: Option<DateTime<Utc>>,
    /// Os campos que esta pessoa preenche ao assinar, com o
    /// valor depois que assinou.
    pub fields: Vec<SignSignerFieldDto>,
    /// Id do signatário (Snowflake).
    pub id: String,
    /// O motivo da devolução, como o servidor do destinatário escreveu.
    /// `null` quando não voltou.
    pub invite_bounce_reason: Option<String>,
    /// Quando o servidor de e-mail do destinatário devolveu o convite em vigor
    /// (RFC 3339). `null` quando não voltou; o "Lembrar" sai na hora
    /// enquanto estiver preenchido.
    pub invite_bounced_at: Option<DateTime<Utc>>,
    /// Quantos convites e lembretes já saíram.
    pub invite_count: i32,
    /// Último convite ou lembrete enviado (RFC 3339). `null` se nenhum saiu.
    pub last_invite_at: Option<DateTime<Utc>>,
    /// Os outros quadros da pessoa, com o aceite de cada um.
    pub marks: Vec<SignMarkDto>,
    /// Nome informado por quem criou o envelope.
    pub name: String,
    /// Quando sai o próximo lembrete automático, passo do plano ou aviso de
    /// prazo (RFC 3339). `null` quando não sai mais nenhum.
    pub next_auto_reminder_at: Option<DateTime<Utc>>,
    /// `step` ou `deadline`: que lembrete sai em `next_auto_reminder_at`.
    /// `null` junto com ele.
    pub next_auto_reminder_kind: Option<SignReminderKind>,
    /// O WhatsApp da pessoa em E.164 (`+5511988887777`).
    /// `null` sem telefone.
    pub phone: Option<String>,
    /// Posição na ordem de assinatura, a partir de 1.
    pub position: i32,
    /// `signer`, `witness`, `approver` ou `copy`.
    pub role: SignSignerRole,
    /// Quando assinou (RFC 3339). `null` se ainda não.
    pub signed_at: Option<DateTime<Utc>>,
    /// Onde o selo visual desta pessoa aparece. `null` sem quadro.
    pub stamp: Option<SignStampDto>,
    /// `pending`, `signed` ou `declined`.
    pub status: SignSignerStatus,
    /// Primeira abertura do link (RFC 3339). `null` se nunca abriu.
    pub viewed_at: Option<DateTime<Utc>>,
    /// Por onde a pessoa abriu a página pela primeira vez. `null` enquanto
    /// não abriu.
    pub viewed_channel: Option<SignViewChannel>,
    /// As mensagens de WhatsApp desta pessoa, da mais antiga para a mais
    /// nova. Vazio na listagem: só o detalhe traz.
    pub whatsapp: Vec<SignWhatsappSendDto>,
}

/// Um campo do formulário que ficou para esta pessoa preencher ao assinar
/// : quem enviou deixou vazio na parte dela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSignerFieldDto {
    /// Onde o valor é escrito, uma caixa por lugar do campo no documento.
    pub boxes: Vec<SignStampDto>,
    /// Quando preencheu (RFC 3339). `null` enquanto não.
    pub filled_at: Option<DateTime<Utc>>,
    /// O tipo, que confere o valor.
    pub kind: SignFormFieldKind,
    /// Limite de caracteres.
    pub max_len: i32,
    /// O nome do campo, como no cadastro.
    pub name: String,
    /// Número na pessoa, a partir de 1. É o que vai em `fields` ao assinar.
    pub number: i32,
    /// Sem valor a pessoa não assina (`sign_fields_pending`).
    pub required: bool,
    /// O valor vai em maiúsculas.
    pub uppercase: bool,
    /// O valor já conferido. `null` enquanto não preenchido.
    pub value: Option<String>,
}

/// Um signatário do envelope, como quem cria o informa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignSignerInput {
    /// E-mail que recebe o convite e o código.
    pub email: String,
    /// Opcional. Quando vem, quem assina precisa digitar o mesmo CPF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_cpf: Option<String>,
    /// Opcional: as rubricas da mesma pessoa, numeradas a
    /// partir de 1 nesta ordem. Fixas: quem assina aceita todas juntas e não
    /// move. Até 200 por pessoa e 600 por envelope; só para quem assina, e
    /// nunca na política ICP-Brasil. Uma assinatura por pessoa: a assinatura
    /// extra saiu em 15/10/2026.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<Vec<SignMarkInputDto>>,
    /// Nome de quem assina, como aparece no convite.
    pub name: String,
    /// Opcional: celular com DDI, ou com DDD para o Brasil.
    /// Com ele o convite e os lembretes saem também por WhatsApp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// `signer` (padrão), `witness`, `approver` ou `copy` (só acompanha).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<SignSignerRole>,
    /// Opcional: onde o selo visual desta pessoa aparece no documento
    /// assinado. Só para quem assina; `copy` com quadro é recusado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub stamp: Nullable<SignStampDto>,
}

impl SignSignerInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            expected_cpf: None,
            marks: None,
            phone: None,
            role: None,
            stamp: Nullable::Absent,
        }
    }

    /// Preenche `expected_cpf`.
    #[must_use]
    #[inline]
    pub fn expected_cpf(mut self, expected_cpf: impl Into<String>) -> Self {
        self.expected_cpf = Some(expected_cpf.into());
        self
    }

    /// Preenche `marks`.
    #[must_use]
    #[inline]
    pub fn marks(mut self, marks: impl IntoIterator<Item = impl Into<SignMarkInputDto>>) -> Self {
        self.marks = Some(marks.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// Preenche `role`.
    #[must_use]
    #[inline]
    pub fn role(mut self, role: SignSignerRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Preenche `stamp`.
    #[must_use]
    #[inline]
    pub fn stamp(mut self, stamp: impl Into<Nullable<SignStampDto>>) -> Self {
        self.stamp = stamp.into();
        self
    }
}

string_enum! {
    /// Papel de quem está no envelope: só documenta os valores, o fio é texto.
    pub enum SignSignerRole {
        Signer = "signer",
        Witness = "witness",
        Approver = "approver",
        Copy = "copy",
    }
}

string_enum! {
    /// Estado de quem assina: só documenta os valores, o fio é texto.
    pub enum SignSignerStatus {
        Pending = "pending",
        Signed = "signed",
        Declined = "declined",
    }
}

string_enum! {
    /// Ordem de assinatura: só documenta os valores, o fio é texto.
    pub enum SignSigningOrder {
        Parallel = "parallel",
        Sequential = "sequential",
    }
}

/// O quadro do selo visual, em décimos de milésimo da página como ela aparece
/// (a área visível, já girada), com a origem no canto superior esquerdo.
/// Largura mínima 1200, altura mínima 400, e o quadro inteiro dentro da
/// página: o serviço confere, e confere a página contra o documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignStampDto {
    /// Altura.
    pub h: i32,
    /// A página, a partir de 1.
    pub page: i32,
    /// Largura.
    pub w: i32,
    /// Distância da borda esquerda.
    pub x: i32,
    /// Distância da borda de cima.
    pub y: i32,
}

impl SignStampDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(h: i32, page: i32, w: i32, x: i32, y: i32) -> Self {
        Self { h, page, w, x, y }
    }
}

string_enum! {
    /// Tipo de um quadro gravado (`signature` só antes de 15/10/2026): só documenta os valores, o fio é texto.
    pub enum SignStoredMarkKind {
        Signature = "signature",
        Initials = "initials",
    }
}

/// O conteúdo de um modelo (`POST /v1/sign/templates` e a prévia do editor).
///
/// `{{hoje}}` e `{{organizacao}}` o serviço preenche sozinho; linha que
/// começa com `# ` é cabeçalho. O texto volta normalizado: aspas curvas,
/// travessões, reticências e espaço duro viram os simples, e caractere que o
/// PDF não grava é recusado com o campo apontado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignTemplateBody {
    /// O texto, com lacunas.
    pub body: String,
    /// Os campos, na ordem em que a tela os pede.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<SignTemplateFieldDto>>,
    /// Nome, único entre os modelos ativos da organização.
    pub name: String,
    /// Título do documento, com lacunas.
    pub title: String,
}

impl SignTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>, name: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            name: name.into(),
            title: title.into(),
            fields: None,
        }
    }

    /// Preenche `fields`.
    #[must_use]
    #[inline]
    pub fn fields(
        mut self,
        fields: impl IntoIterator<Item = impl Into<SignTemplateFieldDto>>,
    ) -> Self {
        self.fields = Some(fields.into_iter().map(Into::into).collect());
        self
    }
}

/// Corpo de `POST /v1/sign/templates/preview`: o que está no editor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignTemplateDraftPreviewBody {
    /// Quem ganha vaga de assinatura, na ordem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signers: Option<Vec<SignPreviewSignerDto>>,
    /// O conteúdo, sem gravar.
    pub template: SignTemplateBody,
    /// Valores e pessoas, como na prévia de um modelo gravado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, String>>,
}

impl SignTemplateDraftPreviewBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(template: SignTemplateBody) -> Self {
        Self {
            template,
            signers: None,
            values: None,
        }
    }

    /// Preenche `signers`.
    #[must_use]
    #[inline]
    pub fn signers(
        mut self,
        signers: impl IntoIterator<Item = impl Into<SignPreviewSignerDto>>,
    ) -> Self {
        self.signers = Some(signers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: BTreeMap<String, String>) -> Self {
        self.values = Some(values);
        self
    }
}

/// Um modelo de documento, na versão em vigor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignTemplateDto {
    /// Quando foi arquivado. `null` enquanto ativo.
    pub archived_at: Option<DateTime<Utc>>,
    /// O texto, com lacunas, já normalizado.
    pub body: String,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by: String,
    /// Os campos.
    pub fields: Vec<SignTemplateFieldDto>,
    /// ID (Snowflake).
    pub id: String,
    /// Nome.
    pub name: String,
    /// SHA-256 (hex) do conteúdo: o que a cadeia do envelope guarda.
    pub sha256: String,
    /// Título do documento, com lacunas.
    pub title: String,
    /// Quando (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Quem mudou por último.
    pub updated_by: String,
    /// Versão em vigor: começa em 1 e sobe a cada mudança de conteúdo.
    pub version: i32,
}

/// Um campo de modelo de documento: o que preenche a lacuna `{{key}}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignTemplateFieldDto {
    /// `[a-z][a-z0-9_]{0,39}`: o que vai entre as chaves no texto.
    pub key: String,
    /// Nome do campo na tela.
    pub label: String,
    /// Aceita várias linhas (não pode ir no título).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiline: Option<bool>,
    /// Sem valor, o envelope não é criado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl SignTemplateFieldDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            multiline: None,
            required: None,
        }
    }

    /// Preenche `multiline`.
    #[must_use]
    #[inline]
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.multiline = Some(multiline);
        self
    }

    /// Preenche `required`.
    #[must_use]
    #[inline]
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }
}

/// Corpo de `POST /v1/sign/templates/{id}/preview`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SignTemplatePreviewBody {
    /// Quem ganha vaga de assinatura, na ordem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signers: Option<Vec<SignPreviewSignerDto>>,
    /// Valor de cada campo, pela chave. Lacuna sem valor aparece como
    /// `[rótulo]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, String>>,
}

impl SignTemplatePreviewBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            signers: None,
            values: None,
        }
    }

    /// Preenche `signers`.
    #[must_use]
    #[inline]
    pub fn signers(
        mut self,
        signers: impl IntoIterator<Item = impl Into<SignPreviewSignerDto>>,
    ) -> Self {
        self.signers = Some(signers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: BTreeMap<String, String>) -> Self {
        self.values = Some(values);
        self
    }
}

/// Corpo de `PUT /v1/sign/templates/{id}`: o conteúdo e a versão editada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignTemplateUpdateBody {
    /// A versão que a pessoa editou. Se outra pessoa gravou no meio, `409`
    /// com `sign_template_changed`, e nada se perde em silêncio.
    pub expected_version: i32,
    /// O conteúdo novo.
    pub template: SignTemplateBody,
}

impl SignTemplateUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i32, template: SignTemplateBody) -> Self {
        Self {
            expected_version,
            template,
        }
    }
}

/// Página de modelos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignTemplatesPageDto {
    /// Cursor da próxima página. Vazio na última.
    pub next_page_token: String,
    /// Os modelos da página, do mais novo para o mais antigo.
    pub templates: Vec<SignTemplateDto>,
}

impl crate::Page for SignTemplatesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SignTemplatesPageDto {
    type Item = SignTemplateDto;
    fn into_items(self) -> Vec<SignTemplateDto> {
        self.templates
    }
}

string_enum! {
    /// Quem entra num cofre: só documenta os valores, o fio é texto.
    pub enum SignVaultAudience {
        Organization = "organization",
        Members = "members",
    }
}

/// Uma unidade, grupo ou time da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultAudienceDto {
    /// O id (Snowflake).
    pub id: String,
    /// `group`, `team` ou `unit`.
    pub kind: SignVaultCircleKind,
    /// Quantas pessoas ativas alcança.
    pub member_count: i32,
    /// O nome.
    pub name: String,
}

/// Os públicos achados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultAudiencesDto {
    /// Até 20.
    pub items: Vec<SignVaultAudienceDto>,
}

/// Corpo de `POST /v1/sign/vaults` e `PUT /v1/sign/vaults/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultBody {
    /// `organization` (padrão) ou `members`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<SignVaultAudience>,
    /// Os 6 dígitos do autenticador, quando `require_mfa` está sendo ligado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Descrição. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome, único na organização sem diferença de caixa.
    pub name: String,
    /// Abrir pede o código do autenticador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub require_mfa: Option<bool>,
}

impl SignVaultBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            audience: None,
            code: None,
            description: None,
            require_mfa: None,
        }
    }

    /// Preenche `audience`.
    #[must_use]
    #[inline]
    pub fn audience(mut self, audience: SignVaultAudience) -> Self {
        self.audience = Some(audience);
        self
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `require_mfa`.
    #[must_use]
    #[inline]
    pub fn require_mfa(mut self, require_mfa: bool) -> Self {
        self.require_mfa = Some(require_mfa);
        self
    }
}

string_enum! {
    /// Tipo de círculo da organização que um cofre pode listar: só documenta os valores, o fio é texto.
    pub enum SignVaultCircleKind {
        Group = "group",
        Team = "team",
        Unit = "unit",
    }
}

/// O cofre com a lista e o rastro (só para quem o administra).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultDetailDto {
    /// O rastro, do mais novo ao mais velho. Vazio para quem não administra.
    pub events: Vec<SignVaultEventDto>,
    /// A lista. Vazia para quem não administra.
    pub members: Vec<SignVaultMemberDto>,
    /// O cofre.
    pub vault: SignVaultDto,
}

/// Um cofre do Assinador, como a pessoa o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultDto {
    /// `organization` (a organização entra; quem não está na lista vê só o
    /// que criou) ou `members` (só a lista).
    pub audience: SignVaultAudience,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou (`user:<id>`).
    pub created_by: String,
    /// Descrição.
    pub description: String,
    /// Quantos envelopes guarda; -1 para quem não vê todos ou com ele
    /// trancado.
    #[serde(with = "crate::wire::exact")]
    pub envelope_count: i64,
    /// ID (Snowflake).
    pub id: String,
    /// Quantos documentos importados guarda; -1 nas mesmas condições.
    #[serde(with = "crate::wire::exact")]
    pub import_count: i64,
    /// O cofre padrão ("Contratos"): guarda o que veio sem cofre, nunca se
    /// apaga.
    pub is_default: bool,
    /// Pede o código e não há abertura em vigor para a pessoa.
    pub locked: bool,
    /// Nome.
    pub name: String,
    /// `all` (vê tudo do cofre) ou `own` (só o que criou).
    pub reach: SignVaultReach,
    /// Abrir pede o código do autenticador.
    pub require_mfa: bool,
    /// Com `reach = all`: `reader`, `editor` ou `admin`; vazio com `own`.
    pub role: SignVaultRoleOrEmpty,
    /// Até quando a abertura vale (RFC 3339). `null` sem abertura.
    pub unlocked_until: Option<DateTime<Utc>>,
    /// Última mudança (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Uma linha do rastro de um cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultEventDto {
    /// Quem (`user:<id>`).
    pub actor: String,
    /// Quando (RFC 3339).
    pub at: DateTime<Utc>,
    /// O que mudou, em JSON.
    pub detail: String,
    /// ID.
    pub id: String,
    /// `created`, `updated`, `deleted`, `member_put`, `member_removed`,
    /// `unlocked`, `unlock_refused`, `locked`, `envelope_in`,
    /// `envelope_out`, `document_imported`, `document_deleted`,
    /// `document_in` ou `document_out`.
    pub kind: SignVaultEventKind,
}

string_enum! {
    /// Linha do rastro de um cofre: só documenta os valores, o fio é texto.
    pub enum SignVaultEventKind {
        Created = "created",
        Updated = "updated",
        Deleted = "deleted",
        MemberPut = "member_put",
        MemberRemoved = "member_removed",
        Unlocked = "unlocked",
        UnlockRefused = "unlock_refused",
        Locked = "locked",
        EnvelopeIn = "envelope_in",
        EnvelopeOut = "envelope_out",
        DocumentImported = "document_imported",
        DocumentDeleted = "document_deleted",
        DocumentIn = "document_in",
        DocumentOut = "document_out",
    }
}

/// Corpo de `PUT /v1/sign/vaults/{id}/members`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultMemberBody {
    /// `member`, `group`, `team` ou `unit`.
    pub kind: SignVaultSubjectKind,
    /// `reader`, `editor` ou `admin`.
    pub role: SignVaultRole,
    /// O id do sujeito (Snowflake).
    pub subject_id: String,
}

impl SignVaultMemberBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        kind: SignVaultSubjectKind,
        role: SignVaultRole,
        subject_id: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            role,
            subject_id: subject_id.into(),
        }
    }
}

/// Uma linha da lista de um cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultMemberDto {
    /// Quando (RFC 3339).
    pub granted_at: DateTime<Utc>,
    /// Quem incluiu (`user:<id>`).
    pub granted_by: String,
    /// `member`, `group`, `team` ou `unit`.
    pub kind: SignVaultSubjectKind,
    /// O nome quando entrou na lista.
    pub label: String,
    /// `reader`, `editor` ou `admin`.
    pub role: SignVaultRole,
    /// O id do sujeito (Snowflake).
    pub subject_id: String,
}

/// Uma abertura: o bilhete que o front guarda no cookie e mande de volta no
/// cabeçalho `X-Sign-Vault-Ticket`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultOpeningDto {
    /// O bilhete. Sai só aqui, uma vez.
    pub ticket: String,
    /// Até quando vale (RFC 3339).
    pub until: DateTime<Utc>,
}

string_enum! {
    /// O que a pessoa alcança dos envelopes de um cofre: só documenta os valores, o fio é texto.
    pub enum SignVaultReach {
        All = "all",
        Own = "own",
    }
}

string_enum! {
    /// Papel na lista de um cofre: só documenta os valores, o fio é texto.
    pub enum SignVaultRole {
        Reader = "reader",
        Editor = "editor",
        Admin = "admin",
    }
}

string_enum! {
    /// Papel de quem vê o cofre: só documenta os valores, o fio é
    /// texto. Vazio quando o alcance é `own`.
    pub enum SignVaultRoleOrEmpty {
        Reader = "reader",
        Editor = "editor",
        Admin = "admin",
        Empty = "",
    }
}

/// O cofre criado ou ajustado e, quando o segundo fator acaba de ser ligado
/// com um código, a abertura que ele deu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultSavedDto {
    /// O rastro, do mais novo ao mais velho. Vazio para quem não administra.
    pub events: Vec<SignVaultEventDto>,
    /// A lista. Vazia para quem não administra.
    pub members: Vec<SignVaultMemberDto>,
    /// O cofre.
    pub vault: SignVaultDto,
    /// A abertura, quando houve.
    pub opening: Option<SignVaultOpeningDto>,
}

string_enum! {
    /// Tipo de sujeito na lista de um cofre: só documenta os valores, o fio é texto.
    pub enum SignVaultSubjectKind {
        Member = "member",
        Group = "group",
        Team = "team",
        Unit = "unit",
    }
}

/// Corpo de `POST /v1/sign/vaults/{id}/unlock`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultUnlockBody {
    /// Os 6 dígitos do autenticador.
    pub code: String,
}

impl SignVaultUnlockBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

/// Os cofres que a pessoa vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignVaultsDto {
    /// O padrão primeiro, depois por nome.
    pub vaults: Vec<SignVaultDto>,
}

string_enum! {
    /// Por onde a pessoa abriu a página: só documenta os valores,
    /// o fio é texto.
    pub enum SignViewChannel {
        Email = "email",
        Whatsapp = "whatsapp",
    }
}

string_enum! {
    /// Por que a mensagem de WhatsApp saiu: só documenta os valores.
    pub enum SignWhatsappKind {
        Start = "start",
        Manual = "manual",
        Auto = "auto",
        Deadline = "deadline",
    }
}

string_enum! {
    /// O desfecho no Social: só documenta os valores.
    pub enum SignWhatsappOutcome {
        Pending = "pending",
        Accepted = "accepted",
        Unknown = "unknown",
        Rejected = "rejected",
    }
}

string_enum! {
    /// Por que a mensagem de WhatsApp não saiu: só documenta os valores.
    pub enum SignWhatsappRejection {
        RecipientUnavailable = "recipient_unavailable",
        InvalidRecipient = "invalid_recipient",
        Suppressed = "suppressed",
        QuotaExhausted = "quota_exhausted",
        ConnectionNotReady = "connection_not_ready",
        ConnectionBlocked = "connection_blocked",
        NoSender = "no_sender",
        Unavailable = "unavailable",
        Other = "other",
    }
}

/// Uma mensagem de WhatsApp do convite ou de um lembrete.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignWhatsappSendDto {
    /// Tentativas feitas.
    pub attempts: i32,
    /// Quando entrou na fila (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// O tique de entrega (RFC 3339). `null` sem ele.
    pub delivered_at: Option<DateTime<Utc>>,
    /// Id da mensagem na fila (Snowflake).
    pub id: String,
    /// Por que saiu.
    pub kind: SignWhatsappKind,
    /// O desfecho no Social depois do envio. `null` antes dele.
    pub outcome: Option<SignWhatsappOutcome>,
    /// O tique de leitura (RFC 3339). Depende da privacidade de quem
    /// recebe; `null` sem ele. Não para os lembretes.
    pub read_at: Option<DateTime<Utc>>,
    /// A recusa, na mensagem recusada, morta ou à espera de outra
    /// tentativa. `null` sem recusa.
    pub rejection: Option<SignWhatsappRejection>,
    /// Quando o Social aceitou (RFC 3339). `null` antes.
    pub sent_at: Option<DateTime<Utc>>,
    /// Onde está.
    pub state: SignWhatsappState,
}

string_enum! {
    /// Onde a mensagem de WhatsApp está: só documenta os valores.
    pub enum SignWhatsappState {
        Pending = "pending",
        Sent = "sent",
        Rejected = "rejected",
        Dead = "dead",
        Skipped = "skipped",
    }
}
