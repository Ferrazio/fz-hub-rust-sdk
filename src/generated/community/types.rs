//! Tipos do módulo `community`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// A resposta do assistente: uma sugestão, nunca enviada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAssist {
    /// As mensagens citadas (pergunta e busca), sempre entre as que quem pede lê.
    pub citations: Vec<ChatAssistCitation>,
    /// O modelo que respondeu.
    pub model: String,
    /// O texto. Vazio só na busca sem nenhum trecho achado.
    pub text: String,
}

/// Uma pergunta sobre a conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAssistAskBody {
    /// A pergunta (até 4000 caracteres).
    pub question: String,
    /// Opcional: a raiz de uma thread, em vez da linha principal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
}

impl ChatAssistAskBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(question: impl Into<String>) -> Self {
        Self {
            question: question.into(),
            thread_id: None,
        }
    }

    /// Preenche `thread_id`.
    #[must_use]
    #[inline]
    pub fn thread_id(mut self, thread_id: impl Into<String>) -> Self {
        self.thread_id = Some(thread_id.into());
        self
    }
}

/// Uma mensagem que sustenta a resposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAssistCitation {
    /// Quando (RFC 3339).
    pub at: DateTime<Utc>,
    /// Nome do autor.
    pub author_name: String,
    /// A conversa dela.
    pub conversation_id: String,
    /// O começo do texto.
    pub excerpt: String,
    /// A mensagem.
    pub message_id: String,
    /// A raiz, quando a mensagem está numa thread.
    pub parent_id: Option<String>,
}

/// O rascunho a reescrever.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAssistRewriteBody {
    /// O rascunho (até 4000 caracteres).
    pub draft: String,
    /// O tom (padrão `fix`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<ChatAssistTone>,
}

impl ChatAssistRewriteBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(draft: impl Into<String>) -> Self {
        Self {
            draft: draft.into(),
            tone: None,
        }
    }

    /// Preenche `tone`.
    #[must_use]
    #[inline]
    pub fn tone(mut self, tone: ChatAssistTone) -> Self {
        self.tone = Some(tone);
        self
    }
}

/// O recorte da conversa que o assistente lê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ChatAssistScopeBody {
    /// Opcional: a raiz de uma thread, em vez da linha principal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
}

impl ChatAssistScopeBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { thread_id: None }
    }

    /// Preenche `thread_id`.
    #[must_use]
    #[inline]
    pub fn thread_id(mut self, thread_id: impl Into<String>) -> Self {
        self.thread_id = Some(thread_id.into());
        self
    }
}

/// Uma pergunta sobre o chat inteiro de quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAssistSearchBody {
    /// A pergunta (até 4000 caracteres).
    pub question: String,
}

impl ChatAssistSearchBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(question: impl Into<String>) -> Self {
        Self {
            question: question.into(),
        }
    }
}

string_enum! {
    /// O tom da reescrita.
    pub enum ChatAssistTone {
        Shorter = "shorter",
        Formal = "formal",
        Friendly = "friendly",
        Fix = "fix",
    }
}

/// Um anexo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAttachmentDto {
    /// Tipo declarado.
    pub content_type: String,
    /// Id.
    pub id: String,
    /// Nome do arquivo.
    pub name: String,
    /// Tamanho.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

/// Uma lista de transmissão nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatBroadcastBody {
    /// Título.
    pub title: String,
    /// De 1 a 256 pessoas além de quem cria.
    pub user_ids: Vec<String>,
}

impl ChatBroadcastBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        title: impl Into<String>,
        user_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            title: title.into(),
            user_ids: user_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Entregas e leituras de uma mensagem de lista de transmissão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatBroadcastStats {
    /// Cópias que o destinatário já leu.
    pub read: i32,
    /// Cópias entregues nas conversas diretas.
    pub sent: i32,
}

/// Um canal novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatChannelBody {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Título.
    pub title: String,
    /// Unidade do IAM.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit_id: Nullable<String>,
    /// `open` ou `private`.
    pub visibility: CommunityChatVisibility,
}

impl ChatChannelBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>, visibility: CommunityChatVisibility) -> Self {
        Self {
            title: title.into(),
            visibility,
            description: Nullable::Absent,
            unit_id: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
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

/// A conversa e os participantes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatConversationDetail {
    /// A conversa.
    pub conversation: ChatConversationSummary,
    /// Participantes ativos.
    pub members: Vec<ChatMemberDto>,
}

/// A conversa de um item de lista pessoal (salvas, threads, busca).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatConversationLabel {
    /// Id.
    pub id: String,
    /// `direct`, `group`, `channel` ou `broadcast`.
    pub kind: CommunityChatKind,
    /// Só na direta: a outra pessoa.
    pub peer: Option<ChatUserDto>,
    /// `null` na direta (a tela mostra `peer`).
    pub title: Option<String>,
}

/// Uma página de conversas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatConversationPage {
    /// Itens.
    pub items: Vec<ChatConversationSummary>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
}

/// O que muda numa conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ChatConversationPatch {
    /// Arquivar ou desarquivar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub archived: Nullable<bool>,
    /// Nova descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Novo título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
}

impl ChatConversationPatch {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            archived: Nullable::Absent,
            description: Nullable::Absent,
            title: Nullable::Absent,
        }
    }

    /// Preenche `archived`.
    #[must_use]
    #[inline]
    pub fn archived(mut self, archived: impl Into<Nullable<bool>>) -> Self {
        self.archived = archived.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }
}

/// Uma conversa na lista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatConversationSummary {
    /// Arquivada.
    pub archived: bool,
    /// Descrição.
    pub description: Option<String>,
    /// Id.
    pub id: String,
    /// `direct`, `group`, `channel` ou `broadcast` (lista de transmissão, que
    /// só o dono vê; `members_count` conta os destinatários).
    pub kind: CommunityChatKind,
    /// A última mensagem.
    pub last_message: Option<ChatLastMessageDto>,
    /// Instante da última mensagem.
    pub last_message_at: Option<DateTime<Utc>>,
    /// Participantes ativos.
    pub members_count: i32,
    /// Menções não lidas.
    pub mentions: i32,
    /// Silenciada por quem pede: sem sininho, nem de menção. Não lidas e
    /// menções seguem contando.
    pub muted: bool,
    /// Até quando (`null` com `muted` = para sempre).
    pub muted_until: Option<DateTime<Utc>>,
    /// Só no canal.
    pub organization_id: Option<String>,
    /// Só na direta: a outra pessoa.
    pub peer: Option<ChatUserDto>,
    /// `admin` ou `member`; `null` quando quem pede não participa (canal
    /// aberto visto de fora).
    pub role: Option<CommunityChatRole>,
    /// Só no canal: o agrupamento (`null` = solto).
    pub section_id: Option<String>,
    /// Só no canal: a ordem dentro do agrupamento (empate cai no id).
    pub section_position: i32,
    /// `null` na direta (a tela mostra `peer`).
    pub title: Option<String>,
    /// Canal ligado a uma unidade do IAM.
    pub unit_id: Option<String>,
    /// Não lidas (teto 999).
    pub unread: i32,
    /// Só no canal: `open` ou `private`.
    pub visibility: Option<CommunityChatVisibility>,
}

/// Abrir a direta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatDirectBody {
    /// A outra pessoa (usuário do tenant).
    pub user_id: String,
}

impl ChatDirectBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

/// O texto novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatEditBody {
    /// As menções do texto novo, inteiras: substituem as anteriores (quem não
    /// participa é descartado). Ausente ou vazio tira todas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mentions: Option<Vec<String>>,
    /// Texto (até 4000 caracteres).
    pub text: String,
}

impl ChatEditBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            mentions: None,
        }
    }

    /// Preenche `mentions`.
    #[must_use]
    #[inline]
    pub fn mentions(mut self, mentions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.mentions = Some(mentions.into_iter().map(Into::into).collect());
        self
    }
}

/// Um grupo novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatGroupBody {
    /// Título (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
    /// De 1 a 49 pessoas além de quem cria.
    pub user_ids: Vec<String>,
}

impl ChatGroupBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(user_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            user_ids: user_ids.into_iter().map(Into::into).collect(),
            title: Nullable::Absent,
        }
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }
}

/// A última mensagem da linha principal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatLastMessageDto {
    /// Nome do autor.
    pub author_name: String,
    /// Autor.
    pub author_user_id: String,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Apagada.
    pub deleted: bool,
    /// Id.
    pub id: String,
    /// Até 140 caracteres; vazio quando apagada.
    pub text_preview: String,
}

/// A previa do primeiro link `https` de uma mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatLinkPreviewDto {
    /// `og:description` ou a metatag `description` (ate 300; pode ser vazio).
    pub description: String,
    /// `og:site_name` (ate 100; vazio: a tela mostra o host do link).
    pub site_name: String,
    /// `og:title` ou o `<title>` da pagina (ate 200 caracteres).
    pub title: String,
    /// O link buscado, como esta na mensagem. Vazio: sem previa.
    pub url: String,
}

/// Um participante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatMemberDto {
    /// Entrada.
    pub joined_at: DateTime<Utc>,
    /// Nome.
    pub name: String,
    /// `admin` ou `member`.
    pub role: CommunityChatRole,
    /// Usuário.
    pub user_id: String,
}

/// Pessoas a incluir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatMembersBody {
    /// Usuários do tenant (até 100 por pedido).
    pub user_ids: Vec<String>,
}

impl ChatMembersBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(user_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            user_ids: user_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Os participantes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatMembersDto {
    /// Participantes ativos.
    pub members: Vec<ChatMemberDto>,
}

/// Uma mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatMessageDto {
    /// Anexos.
    pub attachments: Vec<ChatAttachmentDto>,
    /// Autor.
    pub author: ChatUserDto,
    /// Só na mensagem de lista de transmissão: entregas e leituras.
    pub broadcast: Option<ChatBroadcastStats>,
    /// A chave que o autor mandou no envio: casa o envio otimista com o aviso
    /// do stream.
    pub client_id: String,
    /// Conversa.
    pub conversation_id: String,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Apagada.
    pub deleted: bool,
    /// Última edição.
    pub edited_at: Option<DateTime<Utc>>,
    /// Só na raiz: quem pede segue a thread.
    pub following: bool,
    /// Id.
    pub id: String,
    /// Última resposta.
    pub last_reply_at: Option<DateTime<Utc>>,
    /// Usuários mencionados.
    pub mentions: Vec<String>,
    /// Raiz da thread (`null` na linha principal).
    pub parent_id: Option<String>,
    /// Fixada na conversa.
    pub pinned: bool,
    /// Reações, na ordem em que cada emoji apareceu (vazio quando apagada).
    pub reactions: Vec<ChatReaction>,
    /// Respostas (só na raiz).
    pub reply_count: i32,
    /// Resposta citada: a mensagem que esta cita, com um trecho
    /// mínimo (`null` quando não cita).
    pub reply_to: Option<ChatMessageQuote>,
    /// Salva por quem pede.
    pub saved: bool,
    /// Texto (`""` quando apagada).
    pub text: String,
}

/// Uma janela da linha principal (contrato único de página).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatMessagePage {
    /// Em ordem crescente de id.
    pub items: Vec<ChatMessageDto>,
    /// Cursor opaco das seguintes (mande em `cursor` com `newer=true`);
    /// ausente = a janela chegou na mais recente.
    pub newer_cursor: Option<String>,
    /// Cursor opaco das anteriores (mande em `cursor`); ausente = começo da
    /// conversa.
    pub older_cursor: Option<String>,
}

/// A mensagem citada, como aparece em cima da resposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatMessageQuote {
    /// Anexos da citada (o trecho pode ser vazio numa mensagem só de anexo).
    pub attachment_count: i32,
    /// Autor da citada.
    pub author: ChatUserDto,
    /// A citada foi apagada depois.
    pub deleted: bool,
    /// Id da citada.
    pub message_id: String,
    /// Raiz da thread da citada (`null` quando ela é da linha principal).
    pub parent_id: Option<String>,
    /// Até 140 caracteres do texto, numa linha, com `…` quando corta; `""`
    /// quando apagada.
    pub snippet: String,
}

/// Silenciar a conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ChatMuteBody {
    /// Até quando (RFC 3339, no futuro, até 365 dias). Ausente = para
    /// sempre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub until: Nullable<DateTime<Utc>>,
}

impl ChatMuteBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            until: Nullable::Absent,
        }
    }

    /// Preenche `until`.
    #[must_use]
    #[inline]
    pub fn until(mut self, until: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.until = until.into();
        self
    }
}

/// Uma mensagem fixada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatPinned {
    /// A mensagem.
    pub message: ChatMessageDto,
    /// Quando.
    pub pinned_at: DateTime<Utc>,
    /// Quem fixou.
    pub pinned_by: ChatUserDto,
}

/// Uma página das fixadas, da mais recente para a mais antiga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatPinnedPage {
    /// Itens.
    pub items: Vec<ChatPinned>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
}

/// Canais postos num agrupamento, na ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatPlaceChannelsBody {
    /// De 1 a 500 canais da organização, na ordem que ficam.
    pub conversation_ids: Vec<String>,
    /// O agrupamento (`null` ou ausente = soltar os canais).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub section_id: Nullable<String>,
}

impl ChatPlaceChannelsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(conversation_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            conversation_ids: conversation_ids.into_iter().map(Into::into).collect(),
            section_id: Nullable::Absent,
        }
    }

    /// Preenche `section_id`.
    #[must_use]
    #[inline]
    pub fn section_id(mut self, section_id: impl Into<Nullable<String>>) -> Self {
        self.section_id = section_id.into();
        self
    }
}

/// A presença de uma pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatPresence {
    /// O último sinal (`null` = nunca deu sinal).
    pub seen_at: Option<DateTime<Utc>>,
    /// `online`, `away`, `busy` ou `offline`.
    pub state: CommunityChatPresence,
    /// Usuário.
    pub user_id: String,
}

/// A presença declarada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatPresenceBody {
    /// `online`, `away`, `busy` ou `offline`.
    pub state: CommunityChatDeclaredPresence,
}

impl ChatPresenceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(state: CommunityChatDeclaredPresence) -> Self {
        Self { state }
    }
}

/// A presença de quem divide conversa com quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatPresenceList {
    /// Só quem divide uma conversa ativa com quem pede; os demais ficam de
    /// fora (nem como `offline`).
    pub items: Vec<ChatPresence>,
}

/// Um emoji numa mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatReaction {
    /// Quantas pessoas reagiram com ele.
    pub count: i32,
    /// O emoji.
    pub emoji: String,
    /// Quem pede está entre elas.
    pub mine: bool,
}

/// Quem reagiu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatReactor {
    /// Quando reagiu.
    pub reacted_at: DateTime<Utc>,
    /// A pessoa.
    pub user: ChatUserDto,
}

/// Uma página de quem reagiu, na ordem em que reagiu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatReactorPage {
    /// Itens.
    pub items: Vec<ChatReactor>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
}

/// A última lida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatReadBody {
    /// A mensagem lida.
    pub message_id: String,
}

impl ChatReadBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(message_id: impl Into<String>) -> Self {
        Self {
            message_id: message_id.into(),
        }
    }
}

/// As respostas de uma thread (contrato único de página).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatRepliesPage {
    /// Em ordem crescente de id: sem cursor, as mais recentes.
    pub items: Vec<ChatMessageDto>,
    /// Cursor opaco das respostas anteriores; ausente = a primeira já veio.
    pub older_cursor: Option<String>,
    /// A raiz.
    pub root: ChatMessageDto,
}

/// Uma mensagem salva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSaved {
    /// A conversa dela.
    pub conversation: ChatConversationLabel,
    /// A mensagem.
    pub message: ChatMessageDto,
    /// Quando foi salva.
    pub saved_at: DateTime<Utc>,
}

/// Uma página das salvas, da mais recente para a mais antiga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSavedPage {
    /// Itens.
    pub items: Vec<ChatSaved>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
}

/// Uma mensagem agendada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatScheduleBody {
    /// Até 10 anexos pendentes do próprio autor nesta conversa (ficam
    /// reservados para a agendada).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_ids: Option<Vec<String>>,
    /// Chave do cliente (uuid). Repetir devolve a mesma agendada com 200.
    pub client_id: String,
    /// Usuários mencionados (quem não participa é descartado).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mentions: Option<Vec<String>>,
    /// Raiz da thread.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
    /// Quando sai (RFC 3339, no futuro, até 365 dias); guardado em UTC.
    pub send_at: DateTime<Utc>,
    /// Texto (até 4000 caracteres; pode ser vazio com anexo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl ChatScheduleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(client_id: impl Into<String>, send_at: DateTime<Utc>) -> Self {
        Self {
            client_id: client_id.into(),
            send_at,
            attachment_ids: None,
            mentions: None,
            parent_id: Nullable::Absent,
            text: None,
        }
    }

    /// Preenche `attachment_ids`.
    #[must_use]
    #[inline]
    pub fn attachment_ids(
        mut self,
        attachment_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.attachment_ids = Some(attachment_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `mentions`.
    #[must_use]
    #[inline]
    pub fn mentions(mut self, mentions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.mentions = Some(mentions.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }

    /// Preenche `text`.
    #[must_use]
    #[inline]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }
}

/// Uma mensagem agendada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatScheduled {
    /// Anexos reservados para ela.
    pub attachments: Vec<ChatAttachmentDto>,
    /// Tentativas de envio.
    pub attempts: i32,
    /// A chave do cliente.
    pub client_id: String,
    /// Conversa.
    pub conversation_id: String,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// O motivo da recusa (`no_access`, `archived`, `author_gone`,
    /// `parent_gone`, `invalid`) ou da última falha.
    pub last_error: Option<String>,
    /// Usuários mencionados.
    pub mentions: Vec<String>,
    /// A mensagem, depois que saiu.
    pub message_id: Option<String>,
    /// Raiz da thread (`null` na linha principal).
    pub parent_id: Option<String>,
    /// Quando sai (UTC).
    pub send_at: DateTime<Utc>,
    /// `pending`, `sent`, `canceled`, `refused` ou `dead`.
    pub status: CommunityChatScheduledStatus,
    /// Texto.
    pub text: String,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
    /// A versão, para editar.
    pub version: i32,
}

/// Uma página das agendadas, por horário de saída.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatScheduledPage {
    /// Itens.
    pub items: Vec<ChatScheduled>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
}

/// O que muda numa agendada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatScheduledPatchBody {
    /// As menções novas, inteiras (substituem as antigas).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub mentions: Nullable<Vec<String>>,
    /// Horário novo (RFC 3339, no futuro, até 365 dias).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub send_at: Nullable<DateTime<Utc>>,
    /// Texto novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub text: Nullable<String>,
    /// A versão lida (`version` da agendada).
    pub version: i32,
}

impl ChatScheduledPatchBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i32) -> Self {
        Self {
            version,
            mentions: Nullable::Absent,
            send_at: Nullable::Absent,
            text: Nullable::Absent,
        }
    }

    /// Preenche `mentions`.
    #[must_use]
    #[inline]
    pub fn mentions(mut self, mentions: impl Into<Nullable<Vec<String>>>) -> Self {
        self.mentions = mentions.into();
        self
    }

    /// Preenche `send_at`.
    #[must_use]
    #[inline]
    pub fn send_at(mut self, send_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.send_at = send_at.into();
        self
    }

    /// Preenche `text`.
    #[must_use]
    #[inline]
    pub fn text(mut self, text: impl Into<Nullable<String>>) -> Self {
        self.text = text.into();
        self
    }
}

/// Um trecho achado pela busca.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSearchHit {
    /// A conversa dela.
    pub conversation: ChatConversationLabel,
    /// A mensagem.
    pub message: ChatMessageDto,
}

/// Uma página da busca, da mais nova para a mais velha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSearchPage {
    /// Itens.
    pub items: Vec<ChatSearchHit>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
}

/// Um agrupamento de canais da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSection {
    /// Id.
    pub id: String,
    /// Ordem na organização (0 = primeiro).
    pub position: i32,
    /// Título.
    pub title: String,
}

/// O título de um agrupamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSectionBody {
    /// Título.
    pub title: String,
}

impl ChatSectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

/// Os agrupamentos da organização, na ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSectionList {
    /// Itens.
    pub items: Vec<ChatSection>,
}

/// A ordem nova dos agrupamentos: a lista inteira da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSectionOrderBody {
    /// Ids na ordem nova.
    pub section_ids: Vec<String>,
}

impl ChatSectionOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(section_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            section_ids: section_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Uma mensagem nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatSendBody {
    /// Até 10 anexos pendentes do próprio autor nesta conversa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_ids: Option<Vec<String>>,
    /// Chave do cliente (uuid). Repetir devolve a mesma mensagem com 200.
    pub client_id: String,
    /// Usuários mencionados (quem não participa é descartado).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mentions: Option<Vec<String>>,
    /// Raiz da thread.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
    /// Resposta citada: id de uma mensagem viva da MESMA conversa
    /// (linha principal ou thread). Não vale na lista de transmissão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_to_id: Nullable<String>,
    /// Texto (até 4000 caracteres; pode ser vazio com anexo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl ChatSendBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(client_id: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            attachment_ids: None,
            mentions: None,
            parent_id: Nullable::Absent,
            reply_to_id: Nullable::Absent,
            text: None,
        }
    }

    /// Preenche `attachment_ids`.
    #[must_use]
    #[inline]
    pub fn attachment_ids(
        mut self,
        attachment_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.attachment_ids = Some(attachment_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `mentions`.
    #[must_use]
    #[inline]
    pub fn mentions(mut self, mentions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.mentions = Some(mentions.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }

    /// Preenche `reply_to_id`.
    #[must_use]
    #[inline]
    pub fn reply_to_id(mut self, reply_to_id: impl Into<Nullable<String>>) -> Self {
        self.reply_to_id = reply_to_id.into();
        self
    }

    /// Preenche `text`.
    #[must_use]
    #[inline]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }
}

/// Uma thread seguida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatThread {
    /// A conversa dela.
    pub conversation: ChatConversationLabel,
    /// A última resposta (ou a raiz, sem resposta).
    pub last_activity_at: DateTime<Utc>,
    /// A raiz.
    pub root: ChatMessageDto,
    /// Respostas não lidas (teto 999).
    pub unread: i32,
}

/// Uma página das threads seguidas, da mais ativa para a menos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatThreadPage {
    /// Itens.
    pub items: Vec<ChatThread>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
    /// Threads com resposta não lida, no total (teto 999): o número de
    /// "Threads".
    pub unread_threads: i32,
}

/// "Digitando".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ChatTypingBody {
    /// A raiz, quando digita numa thread.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
}

impl ChatTypingBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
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

/// Uma pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatUserDto {
    /// Convidado sem login que escreveu pelo chat da sala de reunião
    /// : `user_id` é o id do pedido da sala de espera, não uma
    /// conta, e `name` é o nome que ele digitou.
    pub guest: bool,
    /// Nome (vazio se o IAM não respondeu).
    pub name: String,
    /// Usuário.
    pub user_id: String,
}

/// Um convidado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityAttendee {
    /// Nome.
    pub display_name: String,
    /// Com `email`.
    pub email: String,
    /// Tipo.
    pub kind: CommunityAttendeeKind,
    /// Com `member`.
    pub member_id: String,
    /// No coletivo: quantas pessoas ao todo.
    pub member_total: i32,
    /// No coletivo: as primeiras, cada uma com a resposta dela.
    pub members: Vec<CommunityCollectiveMember>,
    /// Presença opcional.
    pub optional: bool,
    /// Quem organiza.
    pub organizer: bool,
    /// Com `person`.
    pub person_id: String,
    /// No coletivo: a unidade, o grupo, o time, a organização ou o tenant.
    pub ref_id: String,
    /// A resposta.
    pub response: Option<CommunityAttendeeResponse>,
}

/// Um convidado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityAttendeeBody {
    /// Nome mostrado (só com `email`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Com `email`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Tipo.
    pub kind: CommunityAttendeeKind,
    /// Com `member`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// Presença opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    /// Com `person`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person_id: Option<String>,
    /// Com `unit`, `group` e `team`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
}

impl CommunityAttendeeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: CommunityAttendeeKind) -> Self {
        Self {
            kind,
            display_name: None,
            email: None,
            member_id: None,
            optional: None,
            person_id: None,
            ref_id: None,
        }
    }

    /// Preenche `display_name`.
    #[must_use]
    #[inline]
    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Some(display_name.into());
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Preenche `member_id`.
    #[must_use]
    #[inline]
    pub fn member_id(mut self, member_id: impl Into<String>) -> Self {
        self.member_id = Some(member_id.into());
        self
    }

    /// Preenche `optional`.
    #[must_use]
    #[inline]
    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = Some(optional);
        self
    }

    /// Preenche `person_id`.
    #[must_use]
    #[inline]
    pub fn person_id(mut self, person_id: impl Into<String>) -> Self {
        self.person_id = Some(person_id.into());
        self
    }

    /// Preenche `ref_id`.
    #[must_use]
    #[inline]
    pub fn ref_id(mut self, ref_id: impl Into<String>) -> Self {
        self.ref_id = Some(ref_id.into());
        self
    }
}

string_enum! {
    /// Tipo de convidado.
    pub enum CommunityAttendeeKind {
        Member = "member",
        Person = "person",
        Email = "email",
        Unit = "unit",
        Group = "group",
        Team = "team",
        Organization = "organization",
        Tenant = "tenant",
    }
}

string_enum! {
    /// A resposta ao convite.
    pub enum CommunityAttendeeResponse {
        NeedsAction = "needs_action",
        Accepted = "accepted",
        Declined = "declined",
        Tentative = "tentative",
    }
}

/// Uma unidade, grupo ou time achado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityAudience {
    /// Id.
    pub id: String,
    /// `unit`, `group` ou `team`.
    pub kind: CommunityAttendeeKind,
    /// Quantos membros ativos.
    pub member_count: i32,
    /// Nome.
    pub name: String,
}

/// Os achados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityAudienceList {
    /// No máximo 20, por nome.
    pub items: Vec<CommunityAudience>,
}

/// Um calendário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityCalendar {
    /// O que quem pede vê dos eventos de visibilidade `default`.
    pub access: CommunityCalendarAccess,
    /// Quem pede cria e edita eventos nele.
    pub can_write: bool,
    /// Chave da paleta.
    pub color: String,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Descrição.
    pub description: String,
    /// Acessos dados (só para o dono).
    pub grants: Vec<CommunityCalendarGrant>,
    /// Id (Snowflake).
    pub id: String,
    /// O pessoal padrão (não se apaga).
    pub is_default: bool,
    /// Nome. Vazio no pessoal padrão: o cliente mostra o rótulo do idioma.
    pub name: String,
    /// Organização do calendário.
    pub organization_id: String,
    /// Dono.
    pub owner_member_id: String,
    /// Nome do dono (vazio nos de quem pede).
    pub owner_name: String,
    /// Quem vê além do dono.
    pub sharing: CommunityCalendarSharing,
    /// Fuso IANA.
    pub timezone: String,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
}

string_enum! {
    /// O que alguém vê de um calendário.
    pub enum CommunityCalendarAccess {
        None = "none",
        Busy = "busy",
        Details = "details",
    }
}

/// Um calendário como se grava.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityCalendarBody {
    /// Chave da paleta (`blue`, `green`). Vazio = `blue`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Acessos dados (troca a lista inteira; só o dono). No máximo 50.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grants: Option<Vec<CommunityCalendarGrant>>,
    /// Nome.
    pub name: String,
    /// Quem vê além do dono. Só o dono muda; quem não é manda o que leu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing: Option<CommunityCalendarSharing>,
    /// Fuso IANA. Vazio = o das preferências.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

impl CommunityCalendarBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: None,
            description: None,
            grants: None,
            sharing: None,
            timezone: None,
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

    /// Preenche `grants`.
    #[must_use]
    #[inline]
    pub fn grants(
        mut self,
        grants: impl IntoIterator<Item = impl Into<CommunityCalendarGrant>>,
    ) -> Self {
        self.grants = Some(grants.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `sharing`.
    #[must_use]
    #[inline]
    pub fn sharing(mut self, sharing: CommunityCalendarSharing) -> Self {
        self.sharing = Some(sharing);
        self
    }

    /// Preenche `timezone`.
    #[must_use]
    #[inline]
    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }
}

/// A assinatura do calendário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityCalendarFeed {
    /// Existe um link ativo.
    pub active: bool,
    /// Criação (ou o último giro), RFC 3339; `null` sem link ativo.
    pub created_at: Option<DateTime<Utc>>,
    /// A última leitura pelo cliente de agenda, RFC 3339; `null` quando nunca
    /// foi lido ou sem link ativo.
    pub last_read_at: Option<DateTime<Utc>>,
    /// Só na criação e no giro: o token.
    pub token: Secret,
}

/// Um acesso dado ao calendário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityCalendarGrant {
    /// `busy` ou `details`.
    pub level: CommunityCalendarAccess,
    /// Nome (só na leitura).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A quem.
    pub subject: CommunityGrantSubject,
    /// O id do membro, grupo, time ou unidade.
    pub subject_id: String,
}

impl CommunityCalendarGrant {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        level: CommunityCalendarAccess,
        subject: CommunityGrantSubject,
        subject_id: impl Into<String>,
    ) -> Self {
        Self {
            level,
            subject,
            subject_id: subject_id.into(),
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

/// Os calendários.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityCalendarList {
    /// Os calendários que quem pede vê: os próprios primeiro (o pessoal
    /// padrão na frente), depois os da organização da sessão, depois os de
    /// outras; no mesmo grupo, pelo id (o nome fica para o cliente ordenar).
    pub items: Vec<CommunityCalendar>,
    /// Cursor da próxima página; vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for CommunityCalendarList {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CommunityCalendarList {
    type Item = CommunityCalendar;
    fn into_items(self) -> Vec<CommunityCalendar> {
        self.items
    }
}

string_enum! {
    /// Quem vê o calendário além do dono.
    pub enum CommunityCalendarSharing {
        Owner = "owner",
        Busy = "busy",
        Organization = "organization",
        Tenant = "tenant",
    }
}

string_enum! {
    /// Visão padrão da agenda: só documenta os valores, o fio é
    /// texto.
    pub enum CommunityCalendarView {
        Year = "year",
        Month = "month",
        Week = "week",
        Day = "day",
    }
}

string_enum! {
    /// Presença que a pessoa declara: só documenta os
    /// valores, o fio é texto. `busy` é "não perturbe"; `offline` é "aparecer
    /// offline" e vale até a pessoa declarar outro (o stream aberto não a
    /// devolve a online).
    pub enum CommunityChatDeclaredPresence {
        Online = "online",
        Away = "away",
        Busy = "busy",
        Offline = "offline",
    }
}

string_enum! {
    /// Tipo de conversa: só documenta os valores, o fio é texto.
    pub enum CommunityChatKind {
        Direct = "direct",
        Group = "group",
        Channel = "channel",
        Broadcast = "broadcast",
    }
}

string_enum! {
    /// Presença de uma pessoa no chat: só documenta os valores, o
    /// fio é texto.
    pub enum CommunityChatPresence {
        Online = "online",
        Away = "away",
        Busy = "busy",
        Offline = "offline",
    }
}

string_enum! {
    /// Papel na conversa: só documenta os valores, o fio é texto.
    pub enum CommunityChatRole {
        Admin = "admin",
        Member = "member",
    }
}

string_enum! {
    /// Situação de uma mensagem agendada: só documenta os
    /// valores, o fio é texto.
    pub enum CommunityChatScheduledStatus {
        Pending = "pending",
        Sent = "sent",
        Canceled = "canceled",
        Refused = "refused",
        Dead = "dead",
    }
}

string_enum! {
    /// Visibilidade do canal: só documenta os valores, o fio é
    /// texto.
    pub enum CommunityChatVisibility {
        Open = "open",
        Private = "private",
    }
}

/// Uma pessoa de um coletivo convidado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityCollectiveMember {
    /// O membro.
    pub member_id: String,
    /// Nome.
    pub name: String,
    /// A resposta dela.
    pub response: Option<CommunityAttendeeResponse>,
}

/// Criar um evento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityCreateEventBody {
    /// O evento.
    pub draft: CommunityEventDraft,
    /// Repetir com a mesma chave devolve o mesmo evento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
}

impl CommunityCreateEventBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(draft: CommunityEventDraft) -> Self {
        Self {
            draft,
            idempotency_key: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }
}

/// Uma data que foge da semana. Sem intervalos = folga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityDateOverride {
    /// `YYYY-MM-DD`.
    pub date: NaiveDate,
    /// Os intervalos.
    pub ranges: Vec<CommunityTimeRange>,
}

impl CommunityDateOverride {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        date: NaiveDate,
        ranges: impl IntoIterator<Item = impl Into<CommunityTimeRange>>,
    ) -> Self {
        Self {
            date,
            ranges: ranges.into_iter().map(Into::into).collect(),
        }
    }
}

string_enum! {
    /// O alcance de uma mudança numa série.
    pub enum CommunityEditScope {
        This = "this",
        Following = "following",
        All = "all",
    }
}

/// Um evento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityEvent {
    /// Dia inteiro.
    pub all_day: bool,
    /// Convidados (o organizador primeiro).
    pub attendees: Vec<CommunityAttendee>,
    /// Calendário.
    pub calendar_id: String,
    /// Quem pede edita.
    pub can_edit: bool,
    /// Chave da paleta.
    pub color: String,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Descrição.
    pub description: String,
    /// Fim (exclusivo).
    pub end: String,
    /// Id (Snowflake).
    pub id: String,
    /// Local.
    pub location: String,
    /// Só o horário veio: mostrar "Ocupado".
    pub masked: bool,
    /// O código da reunião aberta do evento (a da série, numa ocorrência):
    /// a tela da reunião é `/reuniao/{meeting_code}`. `null` sem "Reunião
    /// online".
    pub meeting_code: Option<String>,
    /// A resposta de quem pede, pelo nome ou por um coletivo.
    pub my_response: Option<CommunityAttendeeResponse>,
    /// Quem organiza.
    pub organizer_member_id: String,
    /// Numa exceção: o início original.
    pub original_start: String,
    /// Numa exceção: a série.
    pub recurring_event_id: String,
    /// Os lembretes do próprio evento (minutos antes); `null` = a preferência
    /// de cada pessoa.
    pub reminders: Option<Vec<i32>>,
    /// RRULE (vazio = único).
    pub rrule: String,
    /// Início.
    pub start: String,
    /// Situação.
    pub status: CommunityEventStatus,
    /// Fuso IANA.
    pub timezone: String,
    /// Título (vazio quando `masked`).
    pub title: String,
    /// Transparência.
    pub transparency: CommunityEventTransparency,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
    /// Para `expected_version`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Link da chamada.
    pub video_url: String,
    /// Visibilidade.
    pub visibility: CommunityEventVisibility,
}

/// O evento como se grava.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityEventDraft {
    /// Dia inteiro: `start` e `end` são `YYYY-MM-DD`, fim exclusivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_day: Option<bool>,
    /// Convidados, sem o organizador (ele entra sozinho). No máximo 99.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attendees: Option<Vec<CommunityAttendeeBody>>,
    /// Calendário. Vazio = o pessoal padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar_id: Option<String>,
    /// Chave da paleta. Vazio = a do calendário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Instante RFC 3339 ou `YYYY-MM-DD` (exclusivo).
    pub end: String,
    /// Local.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// "Reunião online". Ausente = não muda. `true` cria (ou
    /// reabre) a reunião do evento e põe o link em `video_url` (pede
    /// `community.meet.host`); `false` fecha e tira o link. Numa série vale
    /// para a série inteira (`code = meeting_whole_series` numa ocorrência).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub online_meeting: Nullable<bool>,
    /// Link público da reunião criada agora: convidado sem
    /// login entra pela sala de espera. Só vale quando a reunião nasce.
    /// Ausente = o padrão da organização, ou ligado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub online_public: Nullable<bool>,
    /// Lembretes, em minutos antes do início (até 5, de 0 a 40320). Ausente =
    /// a preferência de cada pessoa (só no evento com hora); `[]` = nenhum.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reminders: Nullable<Vec<i32>>,
    /// RRULE do RFC 5545 sem o prefixo. Vazio = único.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rrule: Option<String>,
    /// Instante RFC 3339 ou `YYYY-MM-DD`.
    pub start: String,
    /// Situação. Padrão: `confirmed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<CommunityEventStatus>,
    /// Fuso IANA em que a série é contada. Vazio = o do calendário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Título.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Transparência. Padrão: `busy`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transparency: Option<CommunityEventTransparency>,
    /// Link da chamada (http ou https).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_url: Option<String>,
    /// Visibilidade. Padrão: `default`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<CommunityEventVisibility>,
}

impl CommunityEventDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(end: impl Into<String>, start: impl Into<String>) -> Self {
        Self {
            end: end.into(),
            start: start.into(),
            all_day: None,
            attendees: None,
            calendar_id: None,
            color: None,
            description: None,
            location: None,
            online_meeting: Nullable::Absent,
            online_public: Nullable::Absent,
            reminders: Nullable::Absent,
            rrule: None,
            status: None,
            timezone: None,
            title: None,
            transparency: None,
            video_url: None,
            visibility: None,
        }
    }

    /// Preenche `all_day`.
    #[must_use]
    #[inline]
    pub fn all_day(mut self, all_day: bool) -> Self {
        self.all_day = Some(all_day);
        self
    }

    /// Preenche `attendees`.
    #[must_use]
    #[inline]
    pub fn attendees(
        mut self,
        attendees: impl IntoIterator<Item = impl Into<CommunityAttendeeBody>>,
    ) -> Self {
        self.attendees = Some(attendees.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `calendar_id`.
    #[must_use]
    #[inline]
    pub fn calendar_id(mut self, calendar_id: impl Into<String>) -> Self {
        self.calendar_id = Some(calendar_id.into());
        self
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

    /// Preenche `location`.
    #[must_use]
    #[inline]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Preenche `online_meeting`.
    #[must_use]
    #[inline]
    pub fn online_meeting(mut self, online_meeting: impl Into<Nullable<bool>>) -> Self {
        self.online_meeting = online_meeting.into();
        self
    }

    /// Preenche `online_public`.
    #[must_use]
    #[inline]
    pub fn online_public(mut self, online_public: impl Into<Nullable<bool>>) -> Self {
        self.online_public = online_public.into();
        self
    }

    /// Preenche `reminders`.
    #[must_use]
    #[inline]
    pub fn reminders(mut self, reminders: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.reminders = reminders.into();
        self
    }

    /// Preenche `rrule`.
    #[must_use]
    #[inline]
    pub fn rrule(mut self, rrule: impl Into<String>) -> Self {
        self.rrule = Some(rrule.into());
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: CommunityEventStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Preenche `timezone`.
    #[must_use]
    #[inline]
    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Preenche `transparency`.
    #[must_use]
    #[inline]
    pub fn transparency(mut self, transparency: CommunityEventTransparency) -> Self {
        self.transparency = Some(transparency);
        self
    }

    /// Preenche `video_url`.
    #[must_use]
    #[inline]
    pub fn video_url(mut self, video_url: impl Into<String>) -> Self {
        self.video_url = Some(video_url.into());
        self
    }

    /// Preenche `visibility`.
    #[must_use]
    #[inline]
    pub fn visibility(mut self, visibility: CommunityEventVisibility) -> Self {
        self.visibility = Some(visibility);
        self
    }
}

/// Uma página da busca.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityEventSearchPage {
    /// Do início mais recente ao mais antigo. Pode vir menor que a página: o
    /// que quem pede só vê como "ocupado" sai.
    pub items: Vec<CommunityEvent>,
    /// Cursor da próxima página; vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for CommunityEventSearchPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CommunityEventSearchPage {
    type Item = CommunityEvent;
    fn into_items(self) -> Vec<CommunityEvent> {
        self.items
    }
}

string_enum! {
    /// Situação do evento.
    pub enum CommunityEventStatus {
        Confirmed = "confirmed",
        Tentative = "tentative",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Se o evento ocupa a agenda.
    pub enum CommunityEventTransparency {
        Busy = "busy",
        Free = "free",
    }
}

string_enum! {
    /// Quem vê o conteúdo do evento: o calendário decide, ou o evento fecha ou
    /// abre só ele.
    pub enum CommunityEventVisibility {
        Default = "default",
        Private = "private",
        Organization = "organization",
        Tenant = "tenant",
    }
}

/// O livre e ocupado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityFreeBusy {
    /// Um por membro pedido.
    pub members: Vec<CommunityMemberFreeBusy>,
    /// A leitura passou de um teto: o ocupado está incompleto e o livre não
    /// é confiável. Pedir uma janela menor (ou menos membros).
    pub truncated: bool,
}

string_enum! {
    /// A quem o dono abre o calendário.
    pub enum CommunityGrantSubject {
        Member = "member",
        Group = "group",
        Team = "team",
        Unit = "unit",
    }
}

/// Um erro da importação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityImportError {
    /// Linha do arquivo (1 = a primeira); 0 = o arquivo inteiro.
    pub line: i32,
    /// O que houve.
    pub message: String,
}

string_enum! {
    /// Como a importação termina: primeiro `analyze` mostra o resumo;
    /// a pessoa escolhe `partial` (grava só os válidos, numa transação) ou
    /// `cancel` (nada gravado).
    pub enum CommunityImportMode {
        Analyze = "analyze",
        Partial = "partial",
        Cancel = "cancel",
    }
}

/// O resultado de uma importação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityImportReport {
    /// Os válidos foram gravados (`partial`). Em `analyze` e `cancel` é
    /// `false`, e `created`/`updated` dizem o que entraria.
    pub committed: bool,
    /// Eventos novos.
    pub created: i32,
    /// Até 100 erros, com a linha.
    pub errors: Vec<CommunityImportError>,
    /// `VEVENT` recusados.
    pub failed: i32,
    /// Havia mais erros que os listados.
    pub more_errors: bool,
    /// O arquivo passou do teto de eventos: o resto ficou de fora.
    pub truncated: bool,
    /// Eventos que já existiam iguais.
    pub unchanged: i32,
    /// Eventos que já existiam (mesmo `UID`) e mudaram.
    pub updated: i32,
}

/// Um intervalo de instantes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityInterval {
    /// Fim (exclusivo).
    pub end: DateTime<Utc>,
    /// Início.
    pub start: DateTime<Utc>,
}

string_enum! {
    /// Quem pode ser convidado.
    pub enum CommunityInviteePolicy {
        InternalOnly = "internal_only",
        MembersAndPersons = "members_and_persons",
        Anyone = "anyone",
    }
}

string_enum! {
    /// Como a caixa autentica: só documenta os valores, o fio é texto.
    pub enum CommunityMailAuthKind {
        Password = "password",
        Google = "google",
        Microsoft = "microsoft",
    }
}

string_enum! {
    /// Papel da pasta: só documenta os valores, o fio é texto.
    pub enum CommunityMailFolderRole {
        Inbox = "inbox",
        Sent = "sent",
        Junk = "junk",
        Trash = "trash",
        Drafts = "drafts",
        Archive = "archive",
        Custom = "custom",
    }
}

string_enum! {
    /// Provedor do login da caixa: só documenta os valores, o fio é texto.
    pub enum CommunityMailOAuthProvider {
        Google = "google",
        Microsoft = "microsoft",
    }
}

string_enum! {
    /// Situação da mensagem escrita aqui: só documenta os valores, o fio é texto.
    pub enum CommunityMailOutgoingStatus {
        Draft = "draft",
        Scheduled = "scheduled",
        Sending = "sending",
        Sent = "sent",
        Failed = "failed",
        Unknown = "unknown",
    }
}

string_enum! {
    /// Prioridade da mensagem: só documenta os valores, o fio é texto.
    pub enum CommunityMailPriority {
        Low = "low",
        Normal = "normal",
        High = "high",
    }
}

string_enum! {
    /// Desfecho de um envio: só documenta os valores, o fio é texto.
    pub enum CommunityMailSendStatus {
        Pending = "pending",
        Sent = "sent",
        Failed = "failed",
        Unknown = "unknown",
    }
}

string_enum! {
    /// TLS do servidor: só documenta os valores, o fio é texto.
    pub enum CommunityMailTls {
        Implicit = "implicit",
        Starttls = "starttls",
    }
}

string_enum! {
    /// Espécie da caixa: só documenta os valores, o fio é texto.
    pub enum CommunityMailboxKind {
        Personal = "personal",
        Shared = "shared",
    }
}

string_enum! {
    /// Situação da caixa: só documenta os valores, o fio é texto.
    pub enum CommunityMailboxStatus {
        Pending = "pending",
        Ok = "ok",
        Error = "error",
        ReauthRequired = "reauth_required",
    }
}

string_enum! {
    /// Quem aprova quem espera: só documenta os valores, o fio é texto.
    pub enum CommunityMeetApprovalPolicy {
        Organizer = "organizer",
        Organization = "organization",
        Anyone = "anyone",
    }
}

string_enum! {
    /// O que quem modera pede para ligar: só documenta os valores, o fio é texto.
    pub enum CommunityMeetAskKind {
        Camera = "camera",
        Microphone = "microphone",
    }
}

string_enum! {
    /// Por que a reunião fechou: só documenta os valores, o fio é texto.
    pub enum CommunityMeetClosedReason {
        Ended = "ended",
        OnlineOff = "online_off",
        EventCanceled = "event_canceled",
        EventDeleted = "event_deleted",
    }
}

string_enum! {
    /// O que fazer com os outros aparelhos ao entrar: só documenta os valores, o fio é texto.
    pub enum CommunityMeetDeviceMode {
        Add = "add",
        Transfer = "transfer",
    }
}

string_enum! {
    /// Motor de mídia do nó: só documenta os valores, o fio é texto.
    pub enum CommunityMeetEngine {
        Mediasoup = "mediasoup",
        Str0m = "str0m",
    }
}

string_enum! {
    /// Como quem pede entra na reunião: só documenta os valores, o fio é texto.
    pub enum CommunityMeetEntry {
        Direct = "direct",
        Lobby = "lobby",
    }
}

string_enum! {
    /// Quem entra direto, sem sala de espera: só documenta os valores, o fio é texto.
    pub enum CommunityMeetLobbyBypass {
        Organizers = "organizers",
        Invited = "invited",
        Organization = "organization",
        SignedIn = "signed_in",
    }
}

string_enum! {
    /// Quem pede entrada na sala de espera: só documenta os valores, o fio é texto.
    pub enum CommunityMeetLobbyKind {
        Member = "member",
        Guest = "guest",
    }
}

string_enum! {
    /// Estado de um pedido da sala de espera: só documenta os valores, o fio é texto.
    pub enum CommunityMeetLobbyState {
        Waiting = "waiting",
        Admitted = "admitted",
        Joined = "joined",
        Denied = "denied",
        Expired = "expired",
        Canceled = "canceled",
        Closed = "closed",
    }
}

string_enum! {
    /// Estado de um lugar na reunião: só documenta os valores, o fio é texto.
    pub enum CommunityMeetParticipantState {
        Joined = "joined",
        Left = "left",
        Removed = "removed",
    }
}

string_enum! {
    /// Camada de qualidade do vídeo: só documenta os valores, o fio é texto.
    pub enum CommunityMeetQuality {
        Low = "low",
        Medium = "medium",
        High = "high",
    }
}

string_enum! {
    /// Reação rápida: só documenta os valores, o fio é texto.
    pub enum CommunityMeetReaction {
        Like = "like",
        Heart = "heart",
        Clap = "clap",
        Laugh = "laugh",
        Surprised = "surprised",
        Celebrate = "celebrate",
    }
}

string_enum! {
    /// Por que a gravação parou: só documenta os valores, o fio é texto.
    pub enum CommunityMeetRecordingStop {
        Stopped = "stopped",
        RecorderLeft = "recorder_left",
        Ended = "ended",
    }
}

string_enum! {
    /// A trilha de uma parte: só documenta os valores, o fio é texto.
    pub enum CommunityMeetRecordingTrack {
        Video = "video",
        Audio = "audio",
    }
}

string_enum! {
    /// Papel na reunião: só documenta os valores, o fio é texto.
    pub enum CommunityMeetRole {
        Organizer = "organizer",
        CoOrganizer = "co_organizer",
        Attendee = "attendee",
    }
}

string_enum! {
    /// Por que uma faixa pedida ficou de fora: só documenta os valores, o fio é texto.
    pub enum CommunityMeetSkipReason {
        Gone = "gone",
        Incompatible = "incompatible",
        OwnTrack = "own_track",
    }
}

string_enum! {
    /// Situação da reunião: só documenta os valores, o fio é texto.
    pub enum CommunityMeetStatus {
        Open = "open",
        Closed = "closed",
    }
}

string_enum! {
    /// Origem de uma faixa: só documenta os valores, o fio é texto.
    pub enum CommunityMeetTrackSource {
        Microphone = "microphone",
        Camera = "camera",
        Screen = "screen",
    }
}

string_enum! {
    /// A situação da transcrição de um pedaço: só documenta os valores, o fio é
    /// texto.
    pub enum CommunityMeetTranscriptStatus {
        Pending = "pending",
        Done = "done",
        Refused = "refused",
        Unconfigured = "unconfigured",
        Dead = "dead",
        Erased = "erased",
    }
}

string_enum! {
    /// Quem compartilha a tela: só documenta os valores, o fio é texto.
    pub enum CommunityMeetWhoPresents {
        Everyone = "everyone",
        Presenters = "presenters",
        Webinar = "webinar",
    }
}

/// O livre e ocupado de um membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityMemberFreeBusy {
    /// Disponível pela grade padrão.
    pub available: Vec<CommunityInterval>,
    /// Ocupado, unido e ordenado.
    pub busy: Vec<CommunityInterval>,
    /// O membro.
    pub member_id: String,
    /// Fuso da grade.
    pub timezone: String,
}

/// Uma ocorrência na janela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityOccurrence {
    /// Dia inteiro.
    pub all_day: bool,
    /// Quantos convidados.
    pub attendee_count: i32,
    /// Calendário.
    pub calendar_id: String,
    /// Quem pede edita.
    pub can_edit: bool,
    /// Chave da paleta.
    pub color: String,
    /// Fim (exclusivo).
    pub end: String,
    /// O evento a abrir.
    pub event_id: String,
    /// Tem link de chamada.
    pub has_video: bool,
    /// Início original na série (chave de `this`).
    pub instance_start: String,
    /// Local.
    pub location: String,
    /// Conteúdo escondido.
    pub masked: bool,
    /// A resposta de quem pede, se convidado.
    pub my_response: Option<CommunityAttendeeResponse>,
    /// Quem organiza.
    pub organizer_member_id: String,
    /// Vem de uma série.
    pub recurring: bool,
    /// A série, quando recorrente.
    pub series_id: String,
    /// Início.
    pub start: String,
    /// Situação.
    pub status: CommunityEventStatus,
    /// Fuso IANA.
    pub timezone: String,
    /// Título.
    pub title: String,
    /// Transparência.
    pub transparency: CommunityEventTransparency,
    /// A `version` do evento `event_id` (a exceção quando há, senão a série
    /// ou o evento único): o `expected_version` de editar ou apagar esta
    /// ocorrência (arrastar inclusive). 0 quando mascarado.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// A janela expandida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityOccurrenceList {
    /// Em ordem de início.
    pub items: Vec<CommunityOccurrence>,
    /// Alguma série passou do teto: pedir uma janela menor.
    pub truncated: bool,
}

/// As preferências do membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityPreferences {
    /// Duração de um evento novo, em minutos.
    pub default_duration_minutes: i32,
    /// Lembretes do evento com hora que não escolheu os seus (minutos antes,
    /// até 5). Ausente no `PUT` = mantém os gravados.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_reminders: Nullable<Vec<i32>>,
    /// `year`, `month`, `week` ou `day`.
    pub default_view: CommunityCalendarView,
    /// Fuso IANA.
    pub timezone: String,
    /// 0 = domingo, 1 = segunda.
    pub week_starts_on: i32,
}

impl CommunityPreferences {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        default_duration_minutes: i32,
        default_view: CommunityCalendarView,
        timezone: impl Into<String>,
        week_starts_on: i32,
    ) -> Self {
        Self {
            default_duration_minutes,
            default_view,
            timezone: timezone.into(),
            week_starts_on,
            default_reminders: Nullable::Absent,
        }
    }

    /// Preenche `default_reminders`.
    #[must_use]
    #[inline]
    pub fn default_reminders(mut self, default_reminders: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.default_reminders = default_reminders.into();
        self
    }
}

/// O convite como o convidado de fora vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityPublicInvite {
    /// Dia inteiro.
    pub all_day: bool,
    /// O evento foi cancelado: não há mais o que responder (o `.ics` sai
    /// como `CANCEL`). Convidado tirado ou evento apagado perdem o link (404).
    pub canceled: bool,
    /// Descrição.
    pub description: String,
    /// O e-mail convidado.
    pub email: String,
    /// Fim.
    pub end: String,
    /// Local.
    pub location: String,
    /// Quem convida.
    pub organizer_name: String,
    /// A resposta gravada.
    pub response: Option<CommunityAttendeeResponse>,
    /// RRULE (vazio = único).
    pub rrule: String,
    /// Início (a primeira ocorrência numa série).
    pub start: String,
    /// Fuso IANA.
    pub timezone: String,
    /// Título.
    pub title: String,
    /// Link da chamada.
    pub video_url: String,
}

/// A resposta do convidado de fora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityPublicRespondBody {
    /// `accepted`, `declined` ou `tentative`.
    pub response: CommunityAttendeeResponse,
}

impl CommunityPublicRespondBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(response: CommunityAttendeeResponse) -> Self {
        Self { response }
    }
}

/// A resposta ao convite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityRespondBody {
    /// Numa série: responde só a esta ocorrência (o início original), sem
    /// criar exceção. Ausente = o evento inteiro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub instance_start: Nullable<DateTime<Utc>>,
    /// `accepted`, `declined` ou `tentative`.
    pub response: CommunityAttendeeResponse,
}

impl CommunityRespondBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(response: CommunityAttendeeResponse) -> Self {
        Self {
            response,
            instance_start: Nullable::Absent,
        }
    }

    /// Preenche `instance_start`.
    #[must_use]
    #[inline]
    pub fn instance_start(mut self, instance_start: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.instance_start = instance_start.into();
        self
    }
}

/// Uma grade de horário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunitySchedule {
    /// Id (Snowflake).
    pub id: String,
    /// A grade usada no livre e ocupado.
    pub is_default: bool,
    /// Nome.
    pub name: String,
    /// Datas especiais.
    pub overrides: Vec<CommunityDateOverride>,
    /// Fuso IANA.
    pub timezone: String,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
    /// A semana (só os dias com horário).
    pub weekly: Vec<CommunityWeeklyWindow>,
}

/// Uma grade de horário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CommunityScheduleBody {
    /// A grade usada no livre e ocupado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    /// Nome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Datas especiais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overrides: Option<Vec<CommunityDateOverride>>,
    /// Fuso IANA. Vazio = o das preferências.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// A semana.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekly: Option<Vec<CommunityWeeklyWindow>>,
}

impl CommunityScheduleBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            is_default: None,
            name: None,
            overrides: None,
            timezone: None,
            weekly: None,
        }
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: bool) -> Self {
        self.is_default = Some(is_default);
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `overrides`.
    #[must_use]
    #[inline]
    pub fn overrides(
        mut self,
        overrides: impl IntoIterator<Item = impl Into<CommunityDateOverride>>,
    ) -> Self {
        self.overrides = Some(overrides.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `timezone`.
    #[must_use]
    #[inline]
    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    /// Preenche `weekly`.
    #[must_use]
    #[inline]
    pub fn weekly(
        mut self,
        weekly: impl IntoIterator<Item = impl Into<CommunityWeeklyWindow>>,
    ) -> Self {
        self.weekly = Some(weekly.into_iter().map(Into::into).collect());
        self
    }
}

/// As grades.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityScheduleList {
    /// As grades de quem pede.
    pub items: Vec<CommunitySchedule>,
}

/// A política de convidados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunitySettings {
    /// Domínios aceitos com `anyone`.
    pub allowed_domains: Vec<String>,
    /// Quem pode ser convidado.
    pub invitee_policy: CommunityInviteePolicy,
    /// `organization` (gravada) ou `default`.
    pub source: CommunitySettingsSource,
    /// Última mudança (RFC 3339; `null` no padrão).
    pub updated_at: Option<DateTime<Utc>>,
}

/// A política de convidados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunitySettingsBody {
    /// Com `anyone`: se não vazio, só e-mails destes domínios.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_domains: Option<Vec<String>>,
    /// Quem pode ser convidado.
    pub invitee_policy: CommunityInviteePolicy,
}

impl CommunitySettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(invitee_policy: CommunityInviteePolicy) -> Self {
        Self {
            invitee_policy,
            allowed_domains: None,
        }
    }

    /// Preenche `allowed_domains`.
    #[must_use]
    #[inline]
    pub fn allowed_domains(
        mut self,
        allowed_domains: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.allowed_domains = Some(allowed_domains.into_iter().map(Into::into).collect());
        self
    }
}

string_enum! {
    /// De onde vem a política de convidados: só documenta os
    /// valores, o fio é texto.
    pub enum CommunitySettingsSource {
        Organization = "organization",
        Default = "default",
    }
}

/// Um intervalo do dia, `HH:MM` no fuso da grade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityTimeRange {
    /// Fim (`24:00` vale).
    pub end: String,
    /// Início.
    pub start: String,
}

impl CommunityTimeRange {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(end: impl Into<String>, start: impl Into<String>) -> Self {
        Self {
            end: end.into(),
            start: start.into(),
        }
    }
}

/// A lixeira de quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityTrash {
    /// Os calendários da página, o mais recente primeiro.
    pub calendars: Vec<CommunityTrashedCalendar>,
    /// Os eventos (únicos e séries) da página, o mais recente primeiro.
    pub events: Vec<CommunityTrashedEvent>,
    /// Cursor da próxima página (calendários e eventos andam juntos pelo
    /// instante de exclusão); vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for CommunityTrash {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

/// Um calendário na lixeira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityTrashedCalendar {
    /// O calendário.
    pub calendar: Option<CommunityCalendar>,
    /// Quando foi apagado.
    pub deleted_at: DateTime<Utc>,
    /// Quando sai de vez (15 dias depois).
    pub purge_at: DateTime<Utc>,
}

/// Um evento na lixeira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityTrashedEvent {
    /// Quando foi apagado.
    pub deleted_at: DateTime<Utc>,
    /// O evento.
    pub event: Option<CommunityEvent>,
    /// Quando sai de vez (15 dias depois).
    pub purge_at: DateTime<Utc>,
}

/// Editar um evento.
///
/// Em `all` com `instance_start`, `draft.start` é o da ocorrência aberta: a
/// série inteira anda o mesmo tanto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityUpdateEventBody {
    /// O evento como fica.
    pub draft: CommunityEventDraft,
    /// A `version` do evento do caminho, como foi lida. Obrigatória: versão
    /// velha responde 412 com `code = stale_version`.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
    /// Início original da ocorrência (obrigatório em `this` e `following`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub instance_start: Nullable<DateTime<Utc>>,
    /// Alcance numa série. Padrão: `all`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<CommunityEditScope>,
}

impl CommunityUpdateEventBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(draft: CommunityEventDraft, expected_version: i64) -> Self {
        Self {
            draft,
            expected_version,
            instance_start: Nullable::Absent,
            scope: Nullable::Absent,
        }
    }

    /// Preenche `instance_start`.
    #[must_use]
    #[inline]
    pub fn instance_start(mut self, instance_start: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.instance_start = instance_start.into();
        self
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<CommunityEditScope>>) -> Self {
        self.scope = scope.into();
        self
    }
}

/// Os intervalos de um dia da semana.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommunityWeeklyWindow {
    /// Os intervalos.
    pub ranges: Vec<CommunityTimeRange>,
    /// 0 = domingo... 6 = sábado.
    pub weekday: i32,
}

impl CommunityWeeklyWindow {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        ranges: impl IntoIterator<Item = impl Into<CommunityTimeRange>>,
        weekday: i32,
    ) -> Self {
        Self {
            ranges: ranges.into_iter().map(Into::into).collect(),
            weekday,
        }
    }
}

/// Corpo da ligação de uma caixa por senha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectMailboxBody {
    /// Endereço da caixa.
    pub address: String,
    /// Nome que aparece no "De" (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub display_name: Nullable<String>,
    /// Servidor de leitura.
    pub imap: MailServerDto,
    /// Referência da senha no cofre, só `{{ secrets.NOME }}`, nunca o valor.
    /// Testada antes de gravar quando o cofre já autoriza o Mailer.
    pub password_ref: String,
    /// Servidor de envio.
    pub smtp: MailServerDto,
    /// Usuário (vazio = o endereço).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub username: Nullable<String>,
    /// Cofre onde mora a senha (ou senha de app) da caixa.
    pub vault_id: String,
}

impl ConnectMailboxBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        address: impl Into<String>,
        imap: MailServerDto,
        password_ref: impl Into<String>,
        smtp: MailServerDto,
        vault_id: impl Into<String>,
    ) -> Self {
        Self {
            address: address.into(),
            imap,
            password_ref: password_ref.into(),
            smtp,
            vault_id: vault_id.into(),
            display_name: Nullable::Absent,
            username: Nullable::Absent,
        }
    }

    /// Preenche `display_name`.
    #[must_use]
    #[inline]
    pub fn display_name(mut self, display_name: impl Into<Nullable<String>>) -> Self {
        self.display_name = display_name.into();
        self
    }

    /// Preenche `username`.
    #[must_use]
    #[inline]
    pub fn username(mut self, username: impl Into<Nullable<String>>) -> Self {
        self.username = username.into();
        self
    }
}

/// Corpo da criação de pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateMailFolderBody {
    /// Nome da pasta, sem o caminho.
    pub name: String,
    /// `ref` da pasta de dentro da qual a nova mora (vazio = no topo).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent: Nullable<String>,
}

impl CreateMailFolderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            parent: Nullable::Absent,
        }
    }

    /// Preenche `parent`.
    #[must_use]
    #[inline]
    pub fn parent(mut self, parent: impl Into<Nullable<String>>) -> Self {
        self.parent = parent.into();
        self
    }
}

/// Corpo do começo de um rascunho. No máximo um entre resposta,
/// encaminhamento e continuação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateMailOutgoingBody {
    /// Chave do rascunho, escolhida pela tela (repetir devolve o mesmo).
    pub client_key: String,
    /// O que já está escrito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<MailDraftContentDto>,
    /// Encaminhamento (leva os anexos da original): pasta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub forward_folder: Nullable<String>,
    /// Encaminhamento: UID da original.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub forward_uid: Nullable<i32>,
    /// Continuar um rascunho do servidor: pasta (só a de Rascunhos).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub import_folder: Nullable<String>,
    /// Continuar um rascunho do servidor: UID.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub import_uid: Nullable<i32>,
    /// Resposta: pasta (papel ou número) da original.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_folder: Nullable<String>,
    /// Resposta: UID da original.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_uid: Nullable<i32>,
}

impl CreateMailOutgoingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(client_key: impl Into<String>) -> Self {
        Self {
            client_key: client_key.into(),
            content: None,
            forward_folder: Nullable::Absent,
            forward_uid: Nullable::Absent,
            import_folder: Nullable::Absent,
            import_uid: Nullable::Absent,
            reply_folder: Nullable::Absent,
            reply_uid: Nullable::Absent,
        }
    }

    /// Preenche `content`.
    #[must_use]
    #[inline]
    pub fn content(mut self, content: MailDraftContentDto) -> Self {
        self.content = Some(content);
        self
    }

    /// Preenche `forward_folder`.
    #[must_use]
    #[inline]
    pub fn forward_folder(mut self, forward_folder: impl Into<Nullable<String>>) -> Self {
        self.forward_folder = forward_folder.into();
        self
    }

    /// Preenche `forward_uid`.
    #[must_use]
    #[inline]
    pub fn forward_uid(mut self, forward_uid: impl Into<Nullable<i32>>) -> Self {
        self.forward_uid = forward_uid.into();
        self
    }

    /// Preenche `import_folder`.
    #[must_use]
    #[inline]
    pub fn import_folder(mut self, import_folder: impl Into<Nullable<String>>) -> Self {
        self.import_folder = import_folder.into();
        self
    }

    /// Preenche `import_uid`.
    #[must_use]
    #[inline]
    pub fn import_uid(mut self, import_uid: impl Into<Nullable<i32>>) -> Self {
        self.import_uid = import_uid.into();
        self
    }

    /// Preenche `reply_folder`.
    #[must_use]
    #[inline]
    pub fn reply_folder(mut self, reply_folder: impl Into<Nullable<String>>) -> Self {
        self.reply_folder = reply_folder.into();
        self
    }

    /// Preenche `reply_uid`.
    #[must_use]
    #[inline]
    pub fn reply_uid(mut self, reply_uid: impl Into<Nullable<i32>>) -> Self {
        self.reply_uid = reply_uid.into();
        self
    }
}

/// Desfecho da remoção de pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteMailFolderDto {
    /// Sempre `true` quando a pasta saiu.
    pub deleted: bool,
}

/// Resultado do desligamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteMailboxResultDto {
    /// `false` quando a caixa já não existia.
    pub deleted: bool,
}

/// Corpo da conclusão do login: o bilhete que a tela recebeu na volta do
/// provedor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinishMailOAuthBody {
    /// O `ticket` da query da volta (`mail_login=confirm&ticket=...`).
    pub ticket: String,
}

impl FinishMailOAuthBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ticket: impl Into<String>) -> Self {
        Self {
            ticket: ticket.into(),
        }
    }
}

/// A caixa criada ou reconectada pelo login concluído.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinishMailOAuthDto {
    /// Espécie da caixa: `personal` ou `shared`.
    pub kind: CommunityMailboxKind,
    /// A caixa.
    pub mailbox: MailboxDto,
}

/// Uma mensagem guardada de ou para o endereço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailAddressHitDto {
    /// Cabeçalho.
    pub header: MailMessageHeaderDto,
    /// Endereço da caixa.
    pub mailbox_address: String,
    /// Caixa onde está.
    pub mailbox_id: String,
}

/// Um anexo de mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailAttachmentDto {
    /// `Content-ID` da imagem embutida (vazio se não é).
    pub content_id: String,
    /// Tipo declarado.
    pub content_type: String,
    /// Nome do arquivo.
    pub filename: String,
    /// Posição do anexo na mensagem (usa-se na rota de descida).
    pub index: i32,
    /// Tamanho.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

/// As mensagens guardadas de ou para um endereço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailByAddressDto {
    /// Até 30, da mais nova para a mais velha.
    pub items: Vec<MailAddressHitDto>,
}

/// Uma das conferências do "Testar".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailCheckDto {
    /// Resposta curta do servidor, quando houve.
    pub detail: String,
    /// O servidor aceitou.
    pub ok: bool,
    /// Vazio no `ok`; senão `mail_auth_failed`, `mail_server_unavailable`,
    /// `mail_server_not_allowed`, `mail_server_error`, `mailbox_reauth_required`,
    /// ou a recusa do cofre (`vault_ref_not_found`, `vault_not_authorized`,
    /// `vault_unavailable`).
    pub reason: String,
}

/// O que está escrito num rascunho. Endereço incompleto é aceito até o envio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MailDraftContentDto {
    /// Cópias ocultas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bcc: Option<Vec<String>>,
    /// Cópias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<String>>,
    /// Corpo em HTML (imagem colada vai como anexo `inline` e `cid:` aqui).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Assunto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Corpo em texto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Destinatários.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<String>>,
}

impl MailDraftContentDto {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            bcc: None,
            cc: None,
            html: None,
            subject: None,
            text: None,
            to: None,
        }
    }

    /// Preenche `bcc`.
    #[must_use]
    #[inline]
    pub fn bcc(mut self, bcc: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.bcc = Some(bcc.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `cc`.
    #[must_use]
    #[inline]
    pub fn cc(mut self, cc: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.cc = Some(cc.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `html`.
    #[must_use]
    #[inline]
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html = Some(html.into());
        self
    }

    /// Preenche `subject`.
    #[must_use]
    #[inline]
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Preenche `text`.
    #[must_use]
    #[inline]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Preenche `to`.
    #[must_use]
    #[inline]
    pub fn to(mut self, to: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.to = Some(to.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma pasta da caixa, como o servidor lista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailFolderDto {
    /// Nome para mostrar (`Clientes / Ana`).
    pub label: String,
    /// Nome completo no servidor.
    pub name: String,
    /// O servidor aceita pasta dentro desta.
    pub nestable: bool,
    /// `ref` da pasta de dentro da qual esta mora; vazio no topo.
    pub parent: String,
    /// O que as outras rotas recebem em `{folder}`: o papel ou o número.
    pub r#ref: String,
    /// `inbox`, `sent`, `junk`, `trash`, `drafts`, `archive` ou `custom`.
    pub role: CommunityMailFolderRole,
    /// Mensagens na pasta.
    pub total: i32,
    /// Não lidas na pasta.
    pub unseen: i32,
}

/// As pastas da caixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailFolderListDto {
    /// Entrada, Enviados, Spam, Rascunhos, Arquivo, Lixeira e as da pessoa.
    pub items: Vec<MailFolderDto>,
}

/// Uma mensagem aberta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailMessageDto {
    /// Anexos.
    pub attachments: Vec<MailAttachmentDto>,
    /// Cabeçalho (já marcado como lido).
    pub header: MailMessageHeaderDto,
    /// Corpo em HTML, cru: mostrar só em iframe isolado, sem script.
    pub html: String,
    /// `References`, sem `<>` (para a resposta).
    pub references: Vec<String>,
    /// `Reply-To` (para a resposta).
    pub reply_to: Vec<String>,
    /// Corpo em texto.
    pub text: String,
    /// A conversa guardada, da mais velha para a mais nova (inclui esta), fora
    /// do Spam e da Lixeira; até 50.
    pub thread: Vec<MailMessageHeaderDto>,
    /// O corpo passou do teto e foi cortado.
    pub truncated: bool,
}

/// Cabeçalho de uma mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailMessageHeaderDto {
    /// Respondida.
    pub answered: bool,
    /// Cópias.
    pub cc: Vec<String>,
    /// Marcada com estrela.
    pub flagged: bool,
    /// Pasta: papel ou número (`ref` de `MailFolderDto`).
    pub folder: String,
    /// Papel da pasta: `inbox`, `sent`, `junk`, `trash`, `drafts`, `archive`
    /// ou `custom` (as da pessoa).
    pub folder_role: CommunityMailFolderRole,
    /// Endereço de quem enviou.
    pub from_address: String,
    /// Nome de quem enviou.
    pub from_name: String,
    /// Tem anexo.
    pub has_attachments: bool,
    /// `In-Reply-To`, sem `<>`.
    pub in_reply_to: String,
    /// `Message-ID`, sem `<>`.
    pub message_id: String,
    /// `low`, `normal` ou `high`, como o remetente marcou.
    pub priority: CommunityMailPriority,
    /// Quando respondeu (RFC3339; `null` se ninguém respondeu por aqui).
    pub replied_at: Option<DateTime<Utc>>,
    /// Caixa compartilhada: quem respondeu por aqui (vazio se ninguém).
    pub replied_by_user_id: String,
    /// Lida.
    pub seen: bool,
    /// Data do cabeçalho (RFC3339, `null` se não tem).
    pub sent_at: Option<DateTime<Utc>>,
    /// Tamanho no servidor.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Assunto.
    pub subject: String,
    /// Mensagens da conversa fora do Spam e da Lixeira (1 = só ela).
    pub thread_count: i32,
    /// Destinatários.
    pub to: Vec<String>,
    /// UID no servidor.
    pub uid: i32,
}

/// Uma página de mensagens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailMessagesPageDto {
    /// A pasta listada, com total e não lidas.
    pub folder: MailFolderDto,
    /// Mensagens, da mais nova para a mais velha.
    pub items: Vec<MailMessageHeaderDto>,
    /// Cursor da próxima página. Vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for MailMessagesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MailMessagesPageDto {
    type Item = MailMessageHeaderDto;
    fn into_items(self) -> Vec<MailMessageHeaderDto> {
        self.items
    }
}

/// Uma mensagem escrita aqui: rascunho, agendada, recusada, incerta ou enviada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailOutgoingDto {
    /// Tentativas de envio.
    pub attempts: i32,
    /// Cópias ocultas.
    pub bcc: Vec<String>,
    /// Cópias.
    pub cc: Vec<String>,
    /// Criada (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Quem escreveu.
    pub created_by_user_id: String,
    /// Motivo da recusa.
    pub error: String,
    /// Anexos.
    pub files: Vec<MailOutgoingFileDto>,
    /// Corpo em HTML (vazio na lista).
    pub html: String,
    /// Id da mensagem.
    pub id: String,
    /// Resposta: `Message-ID` da original (vazio se não é resposta).
    pub in_reply_to: String,
    /// Caixa.
    pub mailbox_id: String,
    /// `Message-ID` da mensagem enviada.
    pub message_id: String,
    /// Quando sai (RFC3339; agendada, `null` se não agendada).
    pub send_at: Option<DateTime<Utc>>,
    /// Quando saiu (RFC3339; `null` se ainda não saiu).
    pub sent_at: Option<DateTime<Utc>>,
    /// Há cópia na pasta Rascunhos do servidor.
    pub server_copy: bool,
    /// `draft`, `scheduled`, `sending`, `sent`, `failed` ou `unknown` (pode ter saído).
    pub status: CommunityMailOutgoingStatus,
    /// Assunto.
    pub subject: String,
    /// Corpo em texto (vazio na lista).
    pub text: String,
    /// Destinatários.
    pub to: Vec<String>,
    /// Alterada (RFC3339).
    pub updated_at: DateTime<Utc>,
    /// Quem mexeu por último.
    pub updated_by_user_id: String,
}

/// Um anexo de mensagem escrita aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailOutgoingFileDto {
    /// `Content-ID` da imagem no meio do texto (vazio se não é).
    pub content_id: String,
    /// Tipo.
    pub content_type: String,
    /// Nome do arquivo.
    pub filename: String,
    /// Id do anexo (usa-se na rota de descida e na de remoção).
    pub id: String,
    /// Imagem no meio do texto (`cid:content_id` no HTML).
    pub inline: bool,
    /// Tamanho.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

/// Lista de mensagens escritas aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailOutgoingListDto {
    /// Rascunhos e enviadas da mais recente para a mais antiga; a saída pela hora de sair.
    pub items: Vec<MailOutgoingDto>,
}

/// Desfecho da remoção de um rascunho ou de um anexo dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailOutgoingRemovedDto {
    /// Sempre `true` quando saiu.
    pub deleted: bool,
}

/// Achados da busca no servidor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailSearchDto {
    /// Até 50, da mais nova para a mais velha.
    pub items: Vec<MailMessageHeaderDto>,
}

/// Desfecho de um envio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailSendDto {
    /// Quando foi pedido (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Motivo da falha.
    pub error: String,
    /// Id do envio.
    pub id: String,
    /// `Message-ID` da mensagem enviada.
    pub message_id: String,
    /// `sent`, `failed`, `unknown` (pode ter saído) ou `pending`.
    pub status: CommunityMailSendStatus,
}

/// Servidor IMAP ou SMTP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailServerDto {
    /// Nome do servidor (ex.: `imap.hostinger.com`).
    pub host: String,
    /// Porta (IMAP 993/143, SMTP 465/587).
    pub port: i32,
    /// `implicit` (TLS desde o início) ou `starttls`.
    pub tls: CommunityMailTls,
}

impl MailServerDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(host: impl Into<String>, port: i32, tls: CommunityMailTls) -> Self {
        Self {
            host: host.into(),
            port,
            tls,
        }
    }
}

/// Uma caixa de e-mail ligada. Senha e tokens nunca saem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailboxDto {
    /// Endereço, em minúsculas.
    pub address: String,
    /// `password`, `google` ou `microsoft`.
    pub auth_kind: CommunityMailAuthKind,
    /// Quando foi ligada (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Nome que aparece no "De".
    pub display_name: String,
    /// Id da caixa.
    pub id: String,
    /// Servidor de leitura.
    pub imap: MailServerDto,
    /// `personal` ou `shared`.
    pub kind: CommunityMailboxKind,
    /// Último erro da sincronização (vazio se nenhum).
    pub last_error: String,
    /// Última sincronização (RFC3339, `null` se nunca).
    pub last_sync_at: Option<DateTime<Utc>>,
    /// Aviso de e-mail novo na Entrada (sininho e automações).
    pub notify_new_mail: bool,
    /// Referência da senha no cofre (`{{ secrets.NOME }}`), nunca o valor.
    pub password_ref: String,
    /// Quanto o "Enviar" espera antes de sair (tempo de desfazer), em segundos.
    pub send_delay_secs: i32,
    /// Pasta de enviados achada no servidor (vazio até sincronizar).
    pub sent_folder: String,
    /// Assinatura em HTML, que a tela põe no fim do texto novo.
    pub signature_html: String,
    /// Servidor de envio.
    pub smtp: MailServerDto,
    /// `pending`, `ok`, `error` ou `reauth_required`.
    pub status: CommunityMailboxStatus,
    /// Não lidas na Entrada, entre as guardadas.
    #[serde(with = "crate::wire::exact")]
    pub unread: i64,
    /// Usuário no servidor.
    pub username: String,
    /// Cofre onde mora a senha (vazio = senha antiga, guardada pelo mailer,
    /// ou caixa do Google e da Microsoft).
    pub vault_id: String,
}

/// As caixas do escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailboxListDto {
    /// Caixas, em ordem de endereço.
    pub items: Vec<MailboxDto>,
    /// Provedores de login disponíveis (`google`, `microsoft`).
    pub oauth_providers: Vec<String>,
}

/// Ajustes da caixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailboxSettingsBody {
    /// Aviso de e-mail novo na Entrada (sininho e automações).
    pub notify_new_mail: bool,
    /// Espera do "Enviar", em segundos: 0, 5, 10, 20 ou 30.
    pub send_delay_secs: i32,
    /// Assinatura em HTML (até 20 KB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_html: Option<String>,
}

impl MailboxSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(notify_new_mail: bool, send_delay_secs: i32) -> Self {
        Self {
            notify_new_mail,
            send_delay_secs,
            signature_html: None,
        }
    }

    /// Preenche `signature_html`.
    #[must_use]
    #[inline]
    pub fn signature_html(mut self, signature_html: impl Into<String>) -> Self {
        self.signature_html = Some(signature_html.into());
        self
    }
}

/// Desfecho do "Testar": leitura e envio, cada um por si.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MailboxTestDto {
    /// Leitura (IMAP).
    pub imap: MailCheckDto,
    /// Pasta de Enviados achada (vazio se não achou).
    pub sent_folder: String,
    /// Envio (SMTP).
    pub smtp: MailCheckDto,
}

/// Pedir que ligue algo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetAskBody {
    /// `camera` ou `microphone`.
    pub what: CommunityMeetAskKind,
}

impl MeetAskBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(what: CommunityMeetAskKind) -> Self {
        Self { what }
    }
}

/// Travar ou destravar o áudio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetAudioLockBody {
    /// Travado: só organizador, coorganizador e apresentador se desmutam.
    pub locked: bool,
}

impl MeetAudioLockBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(locked: bool) -> Self {
        Self { locked }
    }
}

/// A conexão de mídia aberta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetConnection {
    /// Id (vai no caminho das rotas de mídia).
    pub connection_id: String,
    /// A primeira mensagem do motor, que o navegador aplica.
    pub first: MeetEnvelope,
    /// Os servidores ICE (TURN com credencial efêmera).
    pub ice_servers: Vec<MeetIceServer>,
    /// Validade da credencial do TURN, em segundos.
    pub ice_ttl_secs: i32,
}

/// O lugar que abre a conexão de mídia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetConnectionBody {
    /// O ICE não alcançou o nó da rede da empresa: a conexão vai para um nó
    /// da plataforma ligado a ele por ponte. Sem efeito numa
    /// reunião da plataforma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside: Option<bool>,
    /// O `seat_id` deste aparelho, devolvido pela entrada.
    pub participant_id: String,
}

impl MeetConnectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(participant_id: impl Into<String>) -> Self {
        Self {
            participant_id: participant_id.into(),
            outside: None,
        }
    }

    /// Preenche `outside`.
    #[must_use]
    #[inline]
    pub fn outside(mut self, outside: bool) -> Self {
        self.outside = Some(outside);
        self
    }
}

/// Um aparelho (lugar) de uma pessoa na reunião.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetDevice {
    /// O aparelho decodifica AV1: a câmera sai em AV1 com SVC só
    /// quando todos os aparelhos da sala decodificam.
    pub av1: bool,
    /// O nome que o cliente mandou no `join` (`null` quando não mandou).
    pub device_label: Option<String>,
    /// Entrada deste aparelho.
    pub joined_at: DateTime<Utc>,
    /// A chave pública ECDH P-256 do aparelho, `null` quando não
    /// mandou.
    pub public_key: Option<String>,
    /// O lugar do aparelho: o `participant_id` das rotas de lugar
    /// (`heartbeat`, `leave`, `connections`) e o `seat_id` do stream.
    pub seat_id: String,
    /// As faixas no ar deste aparelho (vazio na recusa
    /// `already_in_meeting`).
    pub tracks: Vec<MeetTrack>,
    /// O aparelho decodifica VP9: a câmera sai em VP9 com SVC só
    /// quando todos os aparelhos da sala decodificam.
    pub vp9: bool,
}

/// O envelope do motor de mídia: opaco para a API e para o serviço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetEnvelope {
    /// O motor: `mediasoup` ou `str0m` (o que o nó anunciou na conexão).
    pub engine: CommunityMeetEngine,
    /// Texto JSON do motor, até 128 KiB. Nunca interpretado pela plataforma.
    pub payload: String,
    /// A versão do formato do motor.
    pub version: i32,
}

impl MeetEnvelope {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(engine: CommunityMeetEngine, payload: impl Into<String>, version: i32) -> Self {
        Self {
            engine,
            payload: payload.into(),
            version,
        }
    }
}

/// O pedido de entrada do convidado sem login.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetGuestAskBody {
    /// O `challenge_id` de `POST.../challenges`.
    pub challenge_id: String,
    /// O nome que aparece para quem aprova e na sala, 1 a 80 caracteres.
    pub display_name: String,
    /// O e-mail, até 254 caracteres. Só quem aprova com sessão o vê.
    pub email: String,
    /// A resposta: até 64 caracteres.
    pub nonce: String,
}

impl MeetGuestAskBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        challenge_id: impl Into<String>,
        display_name: impl Into<String>,
        email: impl Into<String>,
        nonce: impl Into<String>,
    ) -> Self {
        Self {
            challenge_id: challenge_id.into(),
            display_name: display_name.into(),
            email: email.into(),
            nonce: nonce.into(),
        }
    }
}

/// Levantar ou baixar a mão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHandBody {
    /// O próprio lugar (quem modera baixa a mão de outro lugar).
    pub participant_id: String,
    /// Levantada ou baixada.
    pub raised: bool,
}

impl MeetHandBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(participant_id: impl Into<String>, raised: bool) -> Self {
        Self {
            participant_id: participant_id.into(),
            raised,
        }
    }
}

/// O batimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHeartbeatBody {
    /// Perda de pacotes por mil (a cada 30 s).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub loss_permille: Nullable<i32>,
    /// O `participant.id` devolvido pela entrada.
    pub participant_id: String,
    /// Ida e volta medida pelo cliente, em ms (a cada 30 s).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub rtt_ms: Nullable<i32>,
}

impl MeetHeartbeatBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(participant_id: impl Into<String>) -> Self {
        Self {
            participant_id: participant_id.into(),
            loss_permille: Nullable::Absent,
            rtt_ms: Nullable::Absent,
        }
    }

    /// Preenche `loss_permille`.
    #[must_use]
    #[inline]
    pub fn loss_permille(mut self, loss_permille: impl Into<Nullable<i32>>) -> Self {
        self.loss_permille = loss_permille.into();
        self
    }

    /// Preenche `rtt_ms`.
    #[must_use]
    #[inline]
    pub fn rtt_ms(mut self, rtt_ms: impl Into<Nullable<i32>>) -> Self {
        self.rtt_ms = rtt_ms.into();
        self
    }
}

/// O nó registrado, com o token (só nesta resposta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHost {
    /// Até quando o token vale (24 h); depois, registrar de novo.
    pub expires_at: DateTime<Utc>,
    /// O id do nó (o nó é `dsk-<host_id>`).
    pub host_id: String,
    /// O token do nó: vai ao app pela ponte e nunca volta a aparecer.
    pub token: Secret,
}

/// Um comando para o nó: uma chamada do `MediaNode`, fechada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHostCommand {
    /// O conteúdo binário do pedido, em base64.
    pub body: String,
    /// O id do comando (volta na resposta).
    pub id: String,
    /// Campo `method`.
    pub method: String,
    /// O prazo que resta ao controle, em ms.
    pub timeout_ms: i32,
}

/// Os comandos da vez (lista vazia: nada na espera).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHostCommands {
    /// Em ordem.
    pub commands: Vec<MeetHostCommand>,
}

/// A busca de comandos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHostCommandsBody {
    /// Teto de comandos na resposta, de 1 a 32.
    pub max_commands: i32,
    /// Quanto o nó espera por comando, em ms (teto de 8000; 0 só olha).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<i32>,
}

impl MeetHostCommandsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(max_commands: i32) -> Self {
        Self {
            max_commands,
            wait_ms: None,
        }
    }

    /// Preenche `wait_ms`.
    #[must_use]
    #[inline]
    pub fn wait_ms(mut self, wait_ms: i32) -> Self {
        self.wait_ms = Some(wait_ms);
        self
    }
}

/// Objeto `MeetHostRefusal` da API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHostRefusal {
    /// Campo `code`.
    pub code: i32,
    /// Os detalhes do status, em base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// A mensagem, até 1024 caracteres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// O motivo fechado do nó, quando há.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl MeetHostRefusal {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: i32) -> Self {
        Self {
            code,
            details: None,
            message: None,
            reason: None,
        }
    }

    /// Preenche `details`.
    #[must_use]
    #[inline]
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// O pedido do nó da instalação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHostRegisterBody {
    /// A instalação do app (`[A-Za-z0-9_-]{8,64}`), sorteada pela casca.
    pub installation_id: String,
}

impl MeetHostRegisterBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(installation_id: impl Into<String>) -> Self {
        Self {
            installation_id: installation_id.into(),
        }
    }
}

/// A resposta de um comando: o corpo ou a recusa, um dos dois.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetHostReplyBody {
    /// O conteúdo binário da resposta do método, em base64.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub body: Nullable<String>,
    /// O `id` do comando.
    pub command_id: String,
    /// A recusa do nó.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<MeetHostRefusal>,
}

impl MeetHostReplyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(command_id: impl Into<String>) -> Self {
        Self {
            command_id: command_id.into(),
            body: Nullable::Absent,
            status: Nullable::Absent,
        }
    }

    /// Preenche `body`.
    #[must_use]
    #[inline]
    pub fn body(mut self, body: impl Into<Nullable<String>>) -> Self {
        self.body = body.into();
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: impl Into<Nullable<MeetHostRefusal>>) -> Self {
        self.status = status.into();
        self
    }
}

/// Um servidor ICE (`RTCIceServer`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetIceServer {
    /// Só no TURN: a senha da credencial efêmera.
    pub credential: Option<String>,
    /// `stun:` ou `turn:`.
    pub urls: Vec<String>,
    /// Só no TURN: o usuário da credencial efêmera.
    pub username: Option<String>,
}

/// Os servidores ICE renovados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetIceServers {
    /// Os servidores ICE (TURN com a credencial nova).
    pub ice_servers: Vec<MeetIceServer>,
    /// Validade da credencial nova do TURN, em segundos.
    pub ice_ttl_secs: i32,
}

/// A entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetJoin {
    /// A cada quantos segundos bater (`/heartbeat`).
    pub heartbeat_secs: i32,
    /// O lugar deste aparelho.
    pub participant: MeetParticipant,
    /// O primeiro lugar de antes que saiu na transferência (`null` sem
    /// transferência).
    pub replaced_participant_id: Option<String>,
    /// Todos os lugares de antes que saíram na transferência (cada um
    /// recebe `participant.left` com `replaced`).
    pub replaced_seat_ids: Vec<String>,
    /// O lugar deste aparelho (o mesmo `participant.id`): vai como
    /// `participant_id` nas rotas de lugar e como `seat_id` no stream.
    pub seat_id: String,
}

/// O pedido de entrada. Corpo opcional: sem ele (ou `{}`), quem já está
/// dentro com outro aparelho recebe 409 `already_in_meeting`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MeetJoinBody {
    /// Este aparelho decodifica AV1. Ausente vale `false`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub av1: Nullable<bool>,
    /// O nome deste aparelho ("Notebook", "Celular"), até 60 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub device_label: Nullable<String>,
    /// Com aparelho vivo na reunião: `add` (este aparelho convive com os
    /// outros, até 3; passou, 409 `device_limit`) ou `transfer` (os outros
    /// saem com `replaced`). Sem aparelho vivo, tanto faz.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub device_mode: Nullable<CommunityMeetDeviceMode>,
    /// A chave pública efêmera ECDH P-256 deste aparelho, em base64 (65
    /// bytes crus começando em `0x04`, ou 91 em SPKI). Os outros lugares a
    /// usam para cifrar a chave da sala para este aparelho.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub public_key: Nullable<String>,
    /// Este aparelho decodifica VP9. Ausente vale `false`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub vp9: Nullable<bool>,
}

impl MeetJoinBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            av1: Nullable::Absent,
            device_label: Nullable::Absent,
            device_mode: Nullable::Absent,
            public_key: Nullable::Absent,
            vp9: Nullable::Absent,
        }
    }

    /// Preenche `av1`.
    #[must_use]
    #[inline]
    pub fn av1(mut self, av1: impl Into<Nullable<bool>>) -> Self {
        self.av1 = av1.into();
        self
    }

    /// Preenche `device_label`.
    #[must_use]
    #[inline]
    pub fn device_label(mut self, device_label: impl Into<Nullable<String>>) -> Self {
        self.device_label = device_label.into();
        self
    }

    /// Preenche `device_mode`.
    #[must_use]
    #[inline]
    pub fn device_mode(
        mut self,
        device_mode: impl Into<Nullable<CommunityMeetDeviceMode>>,
    ) -> Self {
        self.device_mode = device_mode.into();
        self
    }

    /// Preenche `public_key`.
    #[must_use]
    #[inline]
    pub fn public_key(mut self, public_key: impl Into<Nullable<String>>) -> Self {
        self.public_key = public_key.into();
        self
    }

    /// Preenche `vp9`.
    #[must_use]
    #[inline]
    pub fn vp9(mut self, vp9: impl Into<Nullable<bool>>) -> Self {
        self.vp9 = vp9.into();
        self
    }
}

/// A chave da sala cifrada para um lugar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetKeyEnvelope {
    /// A chave cifrada com a chave pública do destino, em base64. Opaca.
    pub ciphertext: String,
    /// A época da chave.
    pub epoch: i32,
    /// O lugar destino (outro aparelho da sessão).
    pub to_seat_id: String,
}

impl MeetKeyEnvelope {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ciphertext: impl Into<String>, epoch: i32, to_seat_id: impl Into<String>) -> Self {
        Self {
            ciphertext: ciphertext.into(),
            epoch,
            to_seat_id: to_seat_id.into(),
        }
    }
}

/// O repasse da chave da sala.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetKeysBody {
    /// Um envelope por destino, até 300.
    pub envelopes: Vec<MeetKeyEnvelope>,
    /// O lugar de quem manda.
    pub participant_id: String,
}

impl MeetKeysBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        envelopes: impl IntoIterator<Item = impl Into<MeetKeyEnvelope>>,
        participant_id: impl Into<String>,
    ) -> Self {
        Self {
            envelopes: envelopes.into_iter().map(Into::into).collect(),
            participant_id: participant_id.into(),
        }
    }
}

/// Uma camada do simulcast.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetLayerBody {
    /// Teto da taxa, em kbps.
    pub max_kbps: i32,
    /// `low`, `medium` ou `high`.
    pub quality: CommunityMeetQuality,
    /// Divisor da resolução (1 = cheia).
    pub scale_down_by: i32,
}

impl MeetLayerBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(max_kbps: i32, quality: CommunityMeetQuality, scale_down_by: i32) -> Self {
        Self {
            max_kbps,
            quality,
            scale_down_by,
        }
    }
}

/// Quantos foram admitidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetLobbyAdmitted {
    /// Quantos pedidos esperando passaram a `admitted`.
    pub admitted: i32,
}

/// O pedido de entrada feito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetLobbyAsk {
    /// Só do convidado sem login e só nesta resposta: o token opaco que vai
    /// no cabeçalho `X-Meeting-Guest-Token` de toda chamada dele. O servidor
    /// guarda só o hash; perdido, pedir de novo.
    pub guest_token: Option<Secret>,
    /// O pedido.
    pub request: MeetLobbyEntry,
}

/// Um pedido da sala de espera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetLobbyEntry {
    /// O pedido.
    pub created_at: DateTime<Utc>,
    /// A decisão (`null` sem decisão).
    pub decided_at: Option<DateTime<Utc>>,
    /// O nome.
    pub display_name: String,
    /// O e-mail digitado pelo convidado. `null` para pessoa logada, e sempre
    /// `null` para quem vê sendo convidado.
    pub email: Option<String>,
    /// Esperando: vence aqui (15 min). Admitido: prazo para entrar (15 min).
    pub expires_at: DateTime<Utc>,
    /// `member` (pessoa logada) ou `guest` (convidado sem login).
    pub kind: CommunityMeetLobbyKind,
    /// Id do pedido (vai em `.../lobby/{request_id}/admit` e `/deny`).
    pub request_id: String,
    /// `waiting`, `admitted`, `joined`, `denied`, `expired`, `canceled` ou
    /// `closed`.
    pub state: CommunityMeetLobbyState,
}

/// Quem espera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetLobbyList {
    /// Em ordem de chegada, até 50.
    pub items: Vec<MeetLobbyEntry>,
}

/// Silenciar todos. Corpo opcional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MeetMuteAllBody {
    /// Trava o áudio na mesma ação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_audio: Option<bool>,
}

impl MeetMuteAllBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { lock_audio: None }
    }

    /// Preenche `lock_audio`.
    #[must_use]
    #[inline]
    pub fn lock_audio(mut self, lock_audio: bool) -> Self {
        self.lock_audio = Some(lock_audio);
        self
    }
}

/// Silenciar alguém. Corpo opcional: sem ele, o microfone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MeetMuteBody {
    /// `microphone` (padrão), `camera` (pausa) ou `screen` (encerra a tela).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub source: Nullable<CommunityMeetTrackSource>,
}

impl MeetMuteBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            source: Nullable::Absent,
        }
    }

    /// Preenche `source`.
    #[must_use]
    #[inline]
    pub fn source(mut self, source: impl Into<Nullable<CommunityMeetTrackSource>>) -> Self {
        self.source = source.into();
        self
    }
}

/// Quantos foram silenciados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetMutedAll {
    /// Pessoas silenciadas (quem pede fica de fora).
    pub muted: i32,
}

/// Uma mensagem do navegador ao nó.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetNegotiateBody {
    /// O envelope do motor.
    pub message: MeetEnvelope,
}

impl MeetNegotiateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(message: MeetEnvelope) -> Self {
        Self { message }
    }
}

/// Uma pessoa na reunião. Na lista, uma por pessoa: `id`, `seat_id`,
/// `device_label` e `joined_at` são os do primeiro aparelho (o mais antigo),
/// `tracks` junta as faixas de todos e `devices` traz cada aparelho. No
/// `join`, o lugar que acabou de nascer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetParticipant {
    /// O nome do primeiro aparelho (`null` quando não mandou).
    pub device_label: Option<String>,
    /// Os aparelhos vivos, em ordem de entrada (até 3).
    pub devices: Vec<MeetDevice>,
    /// O nome.
    pub display_name: String,
    /// Convidado sem login: `user_id` é o id do pedido da sala de
    /// espera e `member_id` é `null`.
    pub guest: bool,
    /// Mão levantada desde; `null` com a mão baixa.
    pub hand_raised_at: Option<DateTime<Utc>>,
    /// O lugar do primeiro aparelho (muda a cada entrada). Serve ao
    /// `DELETE.../participants/{participant_id}`, que tira a pessoa inteira.
    pub id: String,
    /// Entrada do primeiro aparelho.
    pub joined_at: DateTime<Utc>,
    /// O membro (`null` para quem não é da organização da reunião).
    pub member_id: Option<String>,
    /// Feito apresentador.
    pub presenter: bool,
    /// A chave pública do primeiro aparelho (as dos outros em `devices`).
    pub public_key: Option<String>,
    /// `organizer`, `co_organizer` ou `attendee`.
    pub role: CommunityMeetRole,
    /// O mesmo valor de `id`.
    pub seat_id: String,
    /// `joined` na lista; `left` ou `removed` só no lugar devolvido.
    pub state: CommunityMeetParticipantState,
    /// As faixas no ar de todos os aparelhos.
    pub tracks: Vec<MeetTrack>,
    /// O usuário (agrupa os aparelhos e os avisos do stream).
    pub user_id: String,
}

/// Quem está dentro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetParticipantList {
    /// Em ordem de entrada.
    pub items: Vec<MeetParticipant>,
}

/// Pausa ou retoma: uma faixa própria OU uma assinatura própria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetPauseBody {
    /// `true` pausa, `false` retoma.
    pub paused: bool,
    /// Uma assinatura própria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub subscription_id: Nullable<String>,
    /// Uma faixa própria (vira `participant.muted` no stream).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub track_id: Nullable<String>,
}

impl MeetPauseBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(paused: bool) -> Self {
        Self {
            paused,
            subscription_id: Nullable::Absent,
            track_id: Nullable::Absent,
        }
    }

    /// Preenche `subscription_id`.
    #[must_use]
    #[inline]
    pub fn subscription_id(mut self, subscription_id: impl Into<Nullable<String>>) -> Self {
        self.subscription_id = subscription_id.into();
        self
    }

    /// Preenche `track_id`.
    #[must_use]
    #[inline]
    pub fn track_id(mut self, track_id: impl Into<Nullable<String>>) -> Self {
        self.track_id = track_id.into();
        self
    }
}

/// Publicar o resumo na conversa da reunião.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetPostSummaryBody {
    /// Chave do cliente (uuid). Repetir devolve a mesma mensagem.
    pub client_id: String,
    /// O idioma do título e da lista publicados; ausente, o do
    /// `Accept-Language` ou o padrão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locale: Nullable<String>,
}

impl MeetPostSummaryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(client_id: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            locale: Nullable::Absent,
        }
    }

    /// Preenche `locale`.
    #[must_use]
    #[inline]
    pub fn locale(mut self, locale: impl Into<Nullable<String>>) -> Self {
        self.locale = locale.into();
        self
    }
}

/// O desafio da prova de trabalho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetPowChallenge {
    /// Vai de volta no pedido.
    pub challenge_id: String,
    /// Bits zero exigidos no começo de `SHA-256(seed + ":" + nonce)`.
    pub difficulty: i32,
    /// Vale até aqui (5 min) e uma vez só.
    pub expires_at: DateTime<Utc>,
    /// A semente (32 hex).
    pub seed: String,
}

/// Fazer ou desfazer apresentador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetPresenterBody {
    /// Apresentador ou não.
    pub presenter: bool,
}

impl MeetPresenterBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(presenter: bool) -> Self {
        Self { presenter }
    }
}

/// Uma faixa a publicar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetPublishBody {
    /// Só vídeo: até 3 camadas, qualidade sem repetir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<MeetLayerBody>>,
    /// O envelope do motor com a oferta da faixa.
    pub message: MeetEnvelope,
    /// `microphone`, `camera` ou `screen`.
    pub source: CommunityMeetTrackSource,
}

impl MeetPublishBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(message: MeetEnvelope, source: CommunityMeetTrackSource) -> Self {
        Self {
            message,
            source,
            layers: None,
        }
    }

    /// Preenche `layers`.
    #[must_use]
    #[inline]
    pub fn layers(mut self, layers: impl IntoIterator<Item = impl Into<MeetLayerBody>>) -> Self {
        self.layers = Some(layers.into_iter().map(Into::into).collect());
        self
    }
}

/// A faixa publicada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetPublished {
    /// A resposta do nó.
    pub reply: Option<MeetEnvelope>,
    /// Id da faixa.
    pub track_id: String,
}

/// O teto de qualidade de uma assinatura de vídeo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetQualityBody {
    /// `low`, `medium` ou `high`.
    pub ceiling: CommunityMeetQuality,
    /// A assinatura própria.
    pub subscription_id: String,
}

impl MeetQualityBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ceiling: CommunityMeetQuality, subscription_id: impl Into<String>) -> Self {
        Self {
            ceiling,
            subscription_id: subscription_id.into(),
        }
    }
}

/// Uma reação rápida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetReactionBody {
    /// O próprio lugar.
    pub participant_id: String,
    /// `like`, `heart`, `clap`, `laugh`, `surprised` ou `celebrate`.
    pub reaction: CommunityMeetReaction,
}

impl MeetReactionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(participant_id: impl Into<String>, reaction: CommunityMeetReaction) -> Self {
        Self {
            participant_id: participant_id.into(),
            reaction,
        }
    }
}

/// Uma gravação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetRecording {
    /// Partes de áudio que chegaram.
    pub audio_parts: i32,
    /// Quem pede gere a reunião (pode excluir depois de parada).
    pub can_delete: bool,
    /// A soma da duração das partes de vídeo, em ms.
    #[serde(with = "crate::wire::exact")]
    pub duration_ms: i64,
    /// Id da gravação.
    pub id: String,
    /// O lugar que grava ou gravou.
    pub recorder_participant_id: String,
    /// A sessão (a vez em que a reunião esteve no ar) gravada.
    pub session_id: String,
    /// A soma do tamanho das partes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Quando começou.
    pub started_at: String,
    /// Quem começou.
    pub started_by_user_id: String,
    /// Por que parou; `null` enquanto grava.
    pub stop_reason: Option<CommunityMeetRecordingStop>,
    /// Quando parou; `null` enquanto grava.
    pub stopped_at: Option<String>,
    /// Partes de vídeo que chegaram.
    pub video_parts: i32,
}

/// A gravação com as partes que chegaram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetRecordingDetail {
    /// Vídeo primeiro, depois áudio, cada trilha pela posição (até 1000).
    pub parts: Vec<MeetRecordingPart>,
    /// A gravação.
    pub recording: MeetRecording,
}

/// Uma página de gravações, da mais nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetRecordingPage {
    /// Itens.
    pub items: Vec<MeetRecording>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
}

/// Uma parte que chegou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetRecordingPart {
    /// `video/webm`, `audio/webm` ou `audio/ogg`.
    pub content_type: String,
    /// Duração, em ms.
    #[serde(with = "crate::wire::exact")]
    pub duration_ms: i64,
    /// Onde a parte começa, em ms desde o começo da gravação.
    #[serde(with = "crate::wire::exact")]
    pub offset_ms: i64,
    /// A posição na trilha, a partir de 0 (a que nunca chegou é buraco).
    pub seq: i32,
    /// Tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// Quem falou (só no áudio).
    pub speakers: Vec<MeetSpeakerSpan>,
    /// `video` ou `audio`.
    pub track: CommunityMeetRecordingTrack,
}

/// O campo `meta` da subida: onde a parte cai no tempo e quem falou nela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MeetRecordingPartMeta {
    /// Duração, em ms.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub duration_ms: Option<i64>,
    /// Onde a parte começa, em ms desde o começo da gravação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub offset_ms: Option<i64>,
    /// Quem falou (só no áudio, até 400 trechos).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speakers: Option<Vec<MeetSpeakerSpan>>,
}

impl MeetRecordingPartMeta {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            duration_ms: None,
            offset_ms: None,
            speakers: None,
        }
    }

    /// Preenche `duration_ms`.
    #[must_use]
    #[inline]
    pub fn duration_ms(mut self, duration_ms: i64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    /// Preenche `offset_ms`.
    #[must_use]
    #[inline]
    pub fn offset_ms(mut self, offset_ms: i64) -> Self {
        self.offset_ms = Some(offset_ms);
        self
    }

    /// Preenche `speakers`.
    #[must_use]
    #[inline]
    pub fn speakers(
        mut self,
        speakers: impl IntoIterator<Item = impl Into<MeetSpeakerSpan>>,
    ) -> Self {
        self.speakers = Some(speakers.into_iter().map(Into::into).collect());
        self
    }
}

/// O resumo da gravação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetRecordingSummary {
    /// Onde começa a transcrição coberta, em ms (0: desde o começo). A
    /// reunião longa resume o trecho final que cabe no assistente.
    #[serde(with = "crate::wire::exact")]
    pub covered_from_ms: i64,
    /// Quando.
    pub created_at: String,
    /// Quem pediu.
    pub created_by_user_id: String,
    /// O modelo que resumiu.
    pub model: String,
    /// Quando foi publicado; `null` antes.
    pub posted_at: Option<String>,
    /// A mensagem da conversa da reunião em que foi publicado; `null` antes.
    pub posted_message_id: Option<String>,
    /// O resumo em tópicos (até 4000 caracteres).
    pub summary: String,
    /// As tarefas (até 20).
    pub todos: Vec<MeetTodo>,
}

/// A resposta do nó.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MeetReply {
    /// `null` quando o nó não tem o que responder.
    pub reply: Option<MeetEnvelope>,
}

/// O lugar de quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetSeatBody {
    /// O `seat_id` deste aparelho, devolvido pela entrada.
    pub participant_id: String,
}

impl MeetSeatBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(participant_id: impl Into<String>) -> Self {
        Self {
            participant_id: participant_id.into(),
        }
    }
}

/// Uma faixa que não entrou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetSkippedTrack {
    /// `gone`, `incompatible` ou `own_track`.
    pub reason: CommunityMeetSkipReason,
    /// A faixa.
    pub track_id: String,
}

/// Um trecho de fala dentro de uma parte de áudio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetSpeakerSpan {
    /// Começo, em ms desde o começo da parte.
    pub from_ms: i32,
    /// O lugar que falou.
    pub participant_id: String,
    /// Fim, em ms desde o começo da parte.
    pub to_ms: i32,
}

impl MeetSpeakerSpan {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(from_ms: i32, participant_id: impl Into<String>, to_ms: i32) -> Self {
        Self {
            from_ms,
            participant_id: participant_id.into(),
            to_ms,
        }
    }
}

/// O destaque para todos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetSpotlightBody {
    /// Até 4 lugares vivos, na ordem; vazio tira o destaque.
    pub participant_ids: Vec<String>,
}

impl MeetSpotlightBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(participant_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            participant_ids: participant_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Começar a gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetStartRecordingBody {
    /// O lugar (aparelho) de quem pede, vivo na sala: é ele que grava.
    pub participant_id: String,
}

impl MeetStartRecordingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(participant_id: impl Into<String>) -> Self {
        Self {
            participant_id: participant_id.into(),
        }
    }
}

/// Faixas a assinar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetSubscribeBody {
    /// Até 50 faixas por pedido.
    pub track_ids: Vec<String>,
}

impl MeetSubscribeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(track_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            track_ids: track_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// O resultado da assinatura em lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetSubscribed {
    /// A oferta que o navegador aplica e confirma por `negotiate` (a
    /// assinatura só corre depois disso); `null` quando nada entrou.
    pub offer: Option<MeetEnvelope>,
    /// As faixas que ficaram de fora.
    pub skipped: Vec<MeetSkippedTrack>,
    /// As assinaturas criadas.
    pub subscriptions: Vec<MeetSubscription>,
}

/// Uma assinatura criada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetSubscription {
    /// A assinatura.
    pub subscription_id: String,
    /// A faixa.
    pub track_id: String,
}

/// Resumir a gravação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MeetSummarizeBody {
    /// O idioma da tela (`pt-BR`, `en-US`); ausente, o do `Accept-Language`
    /// ou o padrão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locale: Nullable<String>,
}

impl MeetSummarizeBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            locale: Nullable::Absent,
        }
    }

    /// Preenche `locale`.
    #[must_use]
    #[inline]
    pub fn locale(mut self, locale: impl Into<Nullable<String>>) -> Self {
        self.locale = locale.into();
        self
    }
}

/// Uma tarefa combinada na reunião.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetTodo {
    /// Quem ficou com ela (um dos nomes da transcrição); `null` sem dono.
    pub owner: Option<String>,
    /// O que fazer, numa linha (até 200 caracteres).
    pub title: String,
}

/// Uma faixa no ar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetTrack {
    /// Id.
    pub id: String,
    /// O lugar (aparelho) que publica; o mesmo valor de `seat_id`.
    pub participant_id: String,
    /// Pausada por quem publica (microfone mudo, câmera desligada).
    pub paused: bool,
    /// O lugar (aparelho) que publica.
    pub seat_id: String,
    /// `microphone`, `camera` ou `screen`.
    pub source: CommunityMeetTrackSource,
}

/// A transcrição de um pedaço de 1 minuto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetTranscriptChunk {
    /// As falas (vazio enquanto não transcreveu).
    pub lines: Vec<MeetTranscriptLine>,
    /// A posição do pedaço na trilha de áudio.
    pub seq: i32,
    /// A situação.
    pub status: CommunityMeetTranscriptStatus,
}

/// Uma fala da transcrição, em ms desde o começo da gravação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetTranscriptLine {
    /// Começo.
    #[serde(with = "crate::wire::exact")]
    pub from_ms: i64,
    /// O nome com que o lugar estava na sala (vazio sem lugar).
    pub name: String,
    /// O lugar de quem falou; `null` quando ninguém estava em destaque.
    pub participant_id: Option<String>,
    /// O que se falou.
    pub text: String,
    /// Fim.
    #[serde(with = "crate::wire::exact")]
    pub to_ms: i64,
}

/// Uma página da transcrição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetTranscriptPage {
    /// Os pedaços, em ordem.
    pub items: Vec<MeetTranscriptChunk>,
    /// Cursor da próxima página (`null` = fim).
    pub next_cursor: Option<String>,
    /// Quantos pedaços em cada situação.
    pub progress: MeetTranscriptProgress,
}

/// Quantos pedaços estão em cada situação, na gravação inteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetTranscriptProgress {
    /// Transcritos.
    pub done: i32,
    /// Recusados, desistidos ou sem servidor de fala.
    pub failed: i32,
    /// Na fila.
    pub pending: i32,
}

/// Assinaturas a encerrar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetUnsubscribeBody {
    /// Até 50 assinaturas próprias.
    pub subscription_ids: Vec<String>,
}

impl MeetUnsubscribeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(subscription_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            subscription_ids: subscription_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// A reunião vista por quem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Meeting {
    /// A política de aprovação deixa quem pede admitir quem espera.
    pub can_approve: bool,
    /// Organizador, coorganizador ou quem administra as reuniões da
    /// organização.
    pub can_manage: bool,
    /// O código do link (`/reuniao/{code}`).
    pub code: String,
    /// Só para quem entra direto ou administra.
    pub detail: Option<MeetingDetail>,
    /// Sempre `true`.
    pub e2ee: bool,
    /// Como quem pede entra: `direct` ou `lobby` (sala de espera: pedir por
    /// `POST.../lobby` e esperar a decisão; o `join` antes dela responde 409
    /// `meeting_lobby_required`).
    pub entry: CommunityMeetEntry,
    /// A gravação no ar; `null` sem nenhuma. Vai também para quem iria
    /// à sala de espera: entrar é aceitar a gravação.
    pub recording_id: Option<String>,
    /// Com `entry = direct`: `organizer`, `co_organizer` ou `attendee`.
    pub role: Option<CommunityMeetRole>,
    /// `open` ou `closed`.
    pub status: CommunityMeetStatus,
}

/// A conversa da reunião vista da sala.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetingChat {
    /// Arquivada: ninguém escreve.
    pub archived: bool,
    /// Quem pede escreve agora (está na sala, ou foi admitido e ainda pode
    /// entrar). Fora da sala, quem é da série só lê.
    pub can_write: bool,
    /// O id da conversa (o mesmo da reunião).
    pub conversation_id: String,
    /// `false` antes de alguém entrar ou escrever: a janela vem vazia.
    pub exists: bool,
    /// Quando ela foi escrita.
    pub last_message_at: Option<DateTime<Utc>>,
    /// A última mensagem da linha principal (`null` sem mensagem).
    pub last_message_id: Option<String>,
    /// Participantes com conta.
    pub members_count: i32,
    /// Título (o do evento).
    pub title: String,
}

/// Uma mensagem do chat da sala: só texto na linha principal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetingChatSendBody {
    /// Chave do cliente (uuid). Repetir devolve a mesma mensagem com 200.
    pub client_id: String,
    /// Texto (1 a 4000 caracteres).
    pub text: String,
}

impl MeetingChatSendBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(client_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            text: text.into(),
        }
    }
}

/// O padrão das reuniões novas da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetingDefaults {
    /// Quem aprova: `organizer`, `organization` ou `anyone`.
    pub approval_policy: CommunityMeetApprovalPolicy,
    /// Quem pede pode mudar (`community.meet.manage`).
    pub can_edit: bool,
    /// Reunião da organização no nó de mídia da rede da empresa quando ele
    /// está no ar; sem ele, na plataforma.
    pub company_network: bool,
    /// Nós da rede da empresa da organização buscando comandos agora.
    pub company_nodes: i32,
    /// Sem nó da empresa no ar, a sala abre no computador de quem a abre,
    /// pelo app desktop; a plataforma assume o que ele não
    /// aguenta.
    pub device_host: bool,
    /// Convidado por e-mail entra direto.
    pub email_guests_bypass: bool,
    /// Quem entra direto: `organizers`, `invited`, `organization` ou
    /// `signed_in`.
    pub lobby_bypass: CommunityMeetLobbyBypass,
    /// A região dos nós da plataforma onde a sala abre; `null` é
    /// a região de casa. Sem vaga nela, a sala abre em outra.
    pub media_region: Option<String>,
    /// Link público.
    pub public_link: bool,
    /// Dias que a gravação parada fica guardada antes de ir sozinha para a
    /// Lixeira do Files; `null` é sem prazo. Vale para todas
    /// as gravações da organização, as antigas também.
    pub recording_retention_days: Option<i32>,
    /// As regiões com nó da plataforma, em ordem. A escolha só faz sentido
    /// com mais de uma.
    pub regions: Vec<String>,
    /// 0 enquanto a organização nunca gravou (vale o da plataforma).
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Quem compartilha a tela: `everyone`, `presenters` ou `webinar` (o público só assiste).
    pub who_presents: CommunityMeetWhoPresents,
}

/// O padrão inteiro (todos os campos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetingDefaultsBody {
    /// `organizer`, `organization` ou `anyone`.
    pub approval_policy: CommunityMeetApprovalPolicy,
    /// Reunião no nó da rede da empresa quando ele está no ar.
    pub company_network: bool,
    /// Reunião no computador de quem abre, pelo app desktop;
    /// ausente é `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_host: Option<bool>,
    /// Convidado por e-mail entra direto.
    pub email_guests_bypass: bool,
    /// A `version` lida (0 quando nunca gravou; 412 `stale_version` se
    /// mudou).
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
    /// `organizers`, `invited`, `organization` ou `signed_in`.
    pub lobby_bypass: CommunityMeetLobbyBypass,
    /// Uma das `regions`; ausente ou `null` volta à região de
    /// casa. Região sem nó é 422.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub media_region: Nullable<String>,
    /// Link público.
    pub public_link: bool,
    /// Prazo de guarda da gravação em dias, de 7 a 3650; ausente ou
    /// `null` é sem prazo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recording_retention_days: Nullable<i32>,
    /// `everyone`, `presenters` ou `webinar`.
    pub who_presents: CommunityMeetWhoPresents,
}

impl MeetingDefaultsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: MeetingDefaultsBodyRequired) -> Self {
        Self {
            approval_policy: required.approval_policy,
            company_network: required.company_network,
            email_guests_bypass: required.email_guests_bypass,
            expected_version: required.expected_version,
            lobby_bypass: required.lobby_bypass,
            public_link: required.public_link,
            who_presents: required.who_presents,
            device_host: None,
            media_region: Nullable::Absent,
            recording_retention_days: Nullable::Absent,
        }
    }

    /// Preenche `device_host`.
    #[must_use]
    #[inline]
    pub fn device_host(mut self, device_host: bool) -> Self {
        self.device_host = Some(device_host);
        self
    }

    /// Preenche `media_region`.
    #[must_use]
    #[inline]
    pub fn media_region(mut self, media_region: impl Into<Nullable<String>>) -> Self {
        self.media_region = media_region.into();
        self
    }

    /// Preenche `recording_retention_days`.
    #[must_use]
    #[inline]
    pub fn recording_retention_days(
        mut self,
        recording_retention_days: impl Into<Nullable<i32>>,
    ) -> Self {
        self.recording_retention_days = recording_retention_days.into();
        self
    }
}

/// Campos obrigatórios de [`MeetingDefaultsBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct MeetingDefaultsBodyRequired {
    /// `organizer`, `organization` ou `anyone`.
    pub approval_policy: CommunityMeetApprovalPolicy,
    /// Reunião no nó da rede da empresa quando ele está no ar.
    pub company_network: bool,
    /// Convidado por e-mail entra direto.
    pub email_guests_bypass: bool,
    /// A `version` lida (0 quando nunca gravou; 412 `stale_version` se
    /// mudou).
    pub expected_version: i64,
    /// `organizers`, `invited`, `organization` ou `signed_in`.
    pub lobby_bypass: CommunityMeetLobbyBypass,
    /// Link público.
    pub public_link: bool,
    /// `everyone`, `presenters` ou `webinar`.
    pub who_presents: CommunityMeetWhoPresents,
}

/// O que só quem entra direto ou administra vê da reunião.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetingDetail {
    /// Quem aprova quem espera: `organizer` (organizador e coorganizadores),
    /// `organization` (quem está dentro e é da organização) ou `anyone`
    /// (qualquer um que está dentro).
    pub approval_policy: CommunityMeetApprovalPolicy,
    /// O áudio da sessão no ar está travado: só organizador,
    /// coorganizador e apresentador se desmutam.
    pub audio_locked: bool,
    /// A conversa da reunião no chat, quando quem pede participa dela.
    pub chat_conversation_id: Option<String>,
    /// Na fechada: `ended`, `online_off`, `event_canceled` ou
    /// `event_deleted`.
    pub closed_reason: Option<CommunityMeetClosedReason>,
    /// Os coorganizadores (membros).
    pub co_organizer_member_ids: Vec<String>,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Sempre `true`: a mídia é cifrada de ponta a ponta.
    pub e2ee: bool,
    /// Convidado por e-mail entra direto.
    pub email_guests_bypass: bool,
    /// O evento da agenda (`null` na reunião sem evento).
    pub event_id: Option<String>,
    /// Id.
    pub id: String,
    /// Pessoas dentro agora.
    pub joined: i32,
    /// Há sessão no ar.
    pub live: bool,
    /// Quem entra direto: `organizers`, `invited`, `organization` ou
    /// `signed_in`.
    pub lobby_bypass: CommunityMeetLobbyBypass,
    /// Trancada: ninguém novo entra nem é admitido.
    pub locked: bool,
    /// A organização da reunião (a do evento).
    pub organization_id: String,
    /// O organizador (membro).
    pub organizer_member_id: String,
    /// A conversa que abriu a reunião instantânea; `null` na do
    /// evento.
    pub origin_conversation_id: Option<String>,
    /// Quem não tem login pode pedir entrada pela sala de espera.
    pub public_link: bool,
    /// Os lugares em destaque para todos, na ordem (D24, até 4).
    pub spotlight_seat_ids: Vec<String>,
    /// O título do evento.
    pub title: String,
    /// Versão (concorrência otimista do `PATCH`).
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Quem compartilha a tela: `everyone`, `presenters` ou `webinar` (D25,: o público só assiste).
    pub who_presents: CommunityMeetWhoPresents,
}

/// O que muda na reunião. Campo ausente não muda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeetingPatch {
    /// Quem aprova: `organizer`, `organization` ou `anyone`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub approval_policy: Nullable<CommunityMeetApprovalPolicy>,
    /// A lista inteira de coorganizadores (membros da organização, até 20;
    /// vazia tira todos).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub co_organizer_member_ids: Nullable<Vec<String>>,
    /// Convidado por e-mail entra direto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub email_guests_bypass: Nullable<bool>,
    /// A `version` lida (412 `stale_version` se mudou).
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
    /// Quem entra direto: `organizers`, `invited`, `organization` ou
    /// `signed_in`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lobby_bypass: Nullable<CommunityMeetLobbyBypass>,
    /// Trancar ou destrancar: trancada, ninguém novo entra (o coorganizador
    /// também pode).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locked: Nullable<bool>,
    /// Quem não tem login pode pedir entrada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub public_link: Nullable<bool>,
    /// Quem compartilha a tela: `everyone`, `presenters` ou `webinar` (D25,: o público só assiste).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub who_presents: Nullable<CommunityMeetWhoPresents>,
}

impl MeetingPatch {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64) -> Self {
        Self {
            expected_version,
            approval_policy: Nullable::Absent,
            co_organizer_member_ids: Nullable::Absent,
            email_guests_bypass: Nullable::Absent,
            lobby_bypass: Nullable::Absent,
            locked: Nullable::Absent,
            public_link: Nullable::Absent,
            who_presents: Nullable::Absent,
        }
    }

    /// Preenche `approval_policy`.
    #[must_use]
    #[inline]
    pub fn approval_policy(
        mut self,
        approval_policy: impl Into<Nullable<CommunityMeetApprovalPolicy>>,
    ) -> Self {
        self.approval_policy = approval_policy.into();
        self
    }

    /// Preenche `co_organizer_member_ids`.
    #[must_use]
    #[inline]
    pub fn co_organizer_member_ids(
        mut self,
        co_organizer_member_ids: impl Into<Nullable<Vec<String>>>,
    ) -> Self {
        self.co_organizer_member_ids = co_organizer_member_ids.into();
        self
    }

    /// Preenche `email_guests_bypass`.
    #[must_use]
    #[inline]
    pub fn email_guests_bypass(mut self, email_guests_bypass: impl Into<Nullable<bool>>) -> Self {
        self.email_guests_bypass = email_guests_bypass.into();
        self
    }

    /// Preenche `lobby_bypass`.
    #[must_use]
    #[inline]
    pub fn lobby_bypass(
        mut self,
        lobby_bypass: impl Into<Nullable<CommunityMeetLobbyBypass>>,
    ) -> Self {
        self.lobby_bypass = lobby_bypass.into();
        self
    }

    /// Preenche `locked`.
    #[must_use]
    #[inline]
    pub fn locked(mut self, locked: impl Into<Nullable<bool>>) -> Self {
        self.locked = locked.into();
        self
    }

    /// Preenche `public_link`.
    #[must_use]
    #[inline]
    pub fn public_link(mut self, public_link: impl Into<Nullable<bool>>) -> Self {
        self.public_link = public_link.into();
        self
    }

    /// Preenche `who_presents`.
    #[must_use]
    #[inline]
    pub fn who_presents(
        mut self,
        who_presents: impl Into<Nullable<CommunityMeetWhoPresents>>,
    ) -> Self {
        self.who_presents = who_presents.into();
        self
    }
}

/// Corpo da mudança de pasta de uma mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MoveMailMessageBody {
    /// `ref` da pasta de destino (`junk` para o Spam, `trash` para a Lixeira).
    pub to: String,
}

impl MoveMailMessageBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(to: impl Into<String>) -> Self {
        Self { to: to.into() }
    }
}

/// Desfecho da mudança de pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MoveMailMessageDto {
    /// A pasta de destino, com total e não lidas.
    pub folder: MailFolderDto,
}

/// A reunião vista pelo link público, sem sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicMeeting {
    /// O código.
    pub code: String,
    /// Sempre `true`.
    pub e2ee: bool,
    /// Há sessão no ar.
    pub live: bool,
    /// Trancada: ninguém novo entra.
    pub locked: bool,
    /// Quem não tem login pode pedir entrada. `false`: a página manda entrar
    /// com a conta.
    pub public_link: bool,
    /// A reunião está sendo gravada.
    pub recording: bool,
    /// `open` ou `closed`.
    pub status: CommunityMeetStatus,
    /// O título do evento (`null` quando o link não é público ou sem evento).
    pub title: Option<String>,
}

/// Corpo da troca de nome de pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RenameMailFolderBody {
    /// Nome novo, no mesmo lugar.
    pub name: String,
}

impl RenameMailFolderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// Corpo do "Enviar" (sem `send_at`: sai depois da espera da caixa) e do
/// "Agendar" (com `send_at`, até um ano).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ScheduleMailOutgoingBody {
    /// Quando sai (RFC3339 com fuso).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub send_at: Nullable<DateTime<Utc>>,
}

impl ScheduleMailOutgoingBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            send_at: Nullable::Absent,
        }
    }

    /// Preenche `send_at`.
    #[must_use]
    #[inline]
    pub fn send_at(mut self, send_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.send_at = send_at.into();
        self
    }
}

/// Corpo de um envio pela caixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendMailBody {
    /// Cópias ocultas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bcc: Option<Vec<String>>,
    /// Cópias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<String>>,
    /// Corpo em HTML (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Chave do envio, escolhida pela tela (repetir devolve o mesmo envio).
    pub idempotency_key: String,
    /// Resposta: pasta (papel ou número) da mensagem original.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_folder: Nullable<String>,
    /// Resposta: UID da mensagem original.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_uid: Nullable<i32>,
    /// Assunto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Corpo em texto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Destinatários.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<String>>,
}

impl SendMailBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            bcc: None,
            cc: None,
            html: None,
            reply_folder: Nullable::Absent,
            reply_uid: Nullable::Absent,
            subject: None,
            text: None,
            to: None,
        }
    }

    /// Preenche `bcc`.
    #[must_use]
    #[inline]
    pub fn bcc(mut self, bcc: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.bcc = Some(bcc.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `cc`.
    #[must_use]
    #[inline]
    pub fn cc(mut self, cc: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.cc = Some(cc.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `html`.
    #[must_use]
    #[inline]
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html = Some(html.into());
        self
    }

    /// Preenche `reply_folder`.
    #[must_use]
    #[inline]
    pub fn reply_folder(mut self, reply_folder: impl Into<Nullable<String>>) -> Self {
        self.reply_folder = reply_folder.into();
        self
    }

    /// Preenche `reply_uid`.
    #[must_use]
    #[inline]
    pub fn reply_uid(mut self, reply_uid: impl Into<Nullable<i32>>) -> Self {
        self.reply_uid = reply_uid.into();
        self
    }

    /// Preenche `subject`.
    #[must_use]
    #[inline]
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Preenche `text`.
    #[must_use]
    #[inline]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Preenche `to`.
    #[must_use]
    #[inline]
    pub fn to(mut self, to: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.to = Some(to.into_iter().map(Into::into).collect());
        self
    }
}

/// Corpo do início do login com Google ou Microsoft.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StartMailOAuthBody {
    /// Reconectar esta caixa (vazio = caixa nova).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub mailbox_id: Nullable<String>,
    /// `google` ou `microsoft`.
    pub provider: CommunityMailOAuthProvider,
}

impl StartMailOAuthBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(provider: CommunityMailOAuthProvider) -> Self {
        Self {
            provider,
            mailbox_id: Nullable::Absent,
        }
    }

    /// Preenche `mailbox_id`.
    #[must_use]
    #[inline]
    pub fn mailbox_id(mut self, mailbox_id: impl Into<Nullable<String>>) -> Self {
        self.mailbox_id = mailbox_id.into();
        self
    }
}

/// A URL do provedor para onde o navegador vai.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StartMailOAuthDto {
    /// URL de autorização do provedor.
    pub authorize_url: String,
}

/// Corpo do "Testar": os dados do formulário. Com `mailbox_id`, o que vier
/// ausente (senha, usuário, servidores) sai da caixa gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct TestMailboxBody {
    /// Endereço da caixa (obrigatório sem `mailbox_id`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub address: Nullable<String>,
    /// Servidor de leitura.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub imap: Nullable<MailServerDto>,
    /// Caixa que o formulário edita (ausente = caixa nova).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub mailbox_id: Nullable<String>,
    /// Referência da senha no cofre (ausente = a gravada).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub password_ref: Nullable<String>,
    /// Servidor de envio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub smtp: Nullable<MailServerDto>,
    /// Usuário (ausente = o gravado, ou o endereço).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub username: Nullable<String>,
    /// Cofre da senha (ausente = a gravada).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub vault_id: Nullable<String>,
}

impl TestMailboxBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            address: Nullable::Absent,
            imap: Nullable::Absent,
            mailbox_id: Nullable::Absent,
            password_ref: Nullable::Absent,
            smtp: Nullable::Absent,
            username: Nullable::Absent,
            vault_id: Nullable::Absent,
        }
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<Nullable<String>>) -> Self {
        self.address = address.into();
        self
    }

    /// Preenche `imap`.
    #[must_use]
    #[inline]
    pub fn imap(mut self, imap: impl Into<Nullable<MailServerDto>>) -> Self {
        self.imap = imap.into();
        self
    }

    /// Preenche `mailbox_id`.
    #[must_use]
    #[inline]
    pub fn mailbox_id(mut self, mailbox_id: impl Into<Nullable<String>>) -> Self {
        self.mailbox_id = mailbox_id.into();
        self
    }

    /// Preenche `password_ref`.
    #[must_use]
    #[inline]
    pub fn password_ref(mut self, password_ref: impl Into<Nullable<String>>) -> Self {
        self.password_ref = password_ref.into();
        self
    }

    /// Preenche `smtp`.
    #[must_use]
    #[inline]
    pub fn smtp(mut self, smtp: impl Into<Nullable<MailServerDto>>) -> Self {
        self.smtp = smtp.into();
        self
    }

    /// Preenche `username`.
    #[must_use]
    #[inline]
    pub fn username(mut self, username: impl Into<Nullable<String>>) -> Self {
        self.username = username.into();
        self
    }

    /// Preenche `vault_id`.
    #[must_use]
    #[inline]
    pub fn vault_id(mut self, vault_id: impl Into<Nullable<String>>) -> Self {
        self.vault_id = vault_id.into();
        self
    }
}

/// Corpo da alteração de uma mensagem (ao menos um campo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateMailMessageBody {
    /// Estrela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub flagged: Nullable<bool>,
    /// Lida (`false` = marcar como não lida).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub seen: Nullable<bool>,
}

impl UpdateMailMessageBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            flagged: Nullable::Absent,
            seen: Nullable::Absent,
        }
    }

    /// Preenche `flagged`.
    #[must_use]
    #[inline]
    pub fn flagged(mut self, flagged: impl Into<Nullable<bool>>) -> Self {
        self.flagged = flagged.into();
        self
    }

    /// Preenche `seen`.
    #[must_use]
    #[inline]
    pub fn seen(mut self, seen: impl Into<Nullable<bool>>) -> Self {
        self.seen = seen.into();
        self
    }
}

/// Corpo da alteração de uma caixa. Campo ausente fica como está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateMailboxBody {
    /// Nome que aparece no "De".
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub display_name: Nullable<String>,
    /// Servidor de leitura.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub imap: Nullable<MailServerDto>,
    /// Referência da senha nova no cofre, só `{{ secrets.NOME }}`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub password_ref: Nullable<String>,
    /// Servidor de envio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub smtp: Nullable<MailServerDto>,
    /// Usuário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub username: Nullable<String>,
    /// Cofre da senha nova (junto com `password_ref`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub vault_id: Nullable<String>,
}

impl UpdateMailboxBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            display_name: Nullable::Absent,
            imap: Nullable::Absent,
            password_ref: Nullable::Absent,
            smtp: Nullable::Absent,
            username: Nullable::Absent,
            vault_id: Nullable::Absent,
        }
    }

    /// Preenche `display_name`.
    #[must_use]
    #[inline]
    pub fn display_name(mut self, display_name: impl Into<Nullable<String>>) -> Self {
        self.display_name = display_name.into();
        self
    }

    /// Preenche `imap`.
    #[must_use]
    #[inline]
    pub fn imap(mut self, imap: impl Into<Nullable<MailServerDto>>) -> Self {
        self.imap = imap.into();
        self
    }

    /// Preenche `password_ref`.
    #[must_use]
    #[inline]
    pub fn password_ref(mut self, password_ref: impl Into<Nullable<String>>) -> Self {
        self.password_ref = password_ref.into();
        self
    }

    /// Preenche `smtp`.
    #[must_use]
    #[inline]
    pub fn smtp(mut self, smtp: impl Into<Nullable<MailServerDto>>) -> Self {
        self.smtp = smtp.into();
        self
    }

    /// Preenche `username`.
    #[must_use]
    #[inline]
    pub fn username(mut self, username: impl Into<Nullable<String>>) -> Self {
        self.username = username.into();
        self
    }

    /// Preenche `vault_id`.
    #[must_use]
    #[inline]
    pub fn vault_id(mut self, vault_id: impl Into<Nullable<String>>) -> Self {
        self.vault_id = vault_id.into();
        self
    }
}
