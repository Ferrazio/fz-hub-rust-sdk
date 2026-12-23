//! Tipos do módulo `social`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{AgentLink, AgentSchedule};
use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Corpo da nota interna, ao escrever e ao editar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddNoteBody {
    /// Texto da nota (1-4000 caracteres).
    pub body: String,
    /// Membros a mencionar (até 20). Quem não é membro ativo da
    /// organização sai calado; cada um com login é avisado no sininho, fora
    /// quem escreve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mention_member_ids: Option<Vec<String>>,
}

impl AddNoteBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            mention_member_ids: None,
        }
    }

    /// Preenche `mention_member_ids`.
    #[must_use]
    #[inline]
    pub fn mention_member_ids(
        mut self,
        mention_member_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.mention_member_ids = Some(mention_member_ids.into_iter().map(Into::into).collect());
        self
    }
}

/// Artigo da base de conhecimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ArticleBody {
    /// Corpo em texto.
    pub body: String,
    /// Categoria (Snowflake).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// `draft` (padrão) ou `published`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<HelpdeskArticleStatus>,
    /// Título.
    pub title: String,
}

impl ArticleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            title: title.into(),
            category_id: Nullable::Absent,
            status: Nullable::Absent,
        }
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: impl Into<Nullable<HelpdeskArticleStatus>>) -> Self {
        self.status = status.into();
        self
    }
}

/// Corpo da atribuição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AssignConversationBody {
    /// Membro que passa a atender. Ausente com `unit_id` ausente = solta de
    /// volta para a fila geral (sem equipe); ausente com `unit_id` = a fila da
    /// equipe.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_id: Nullable<String>,
    /// Equipe que passa a atender: o id de uma unidade
    /// organizacional do IAM (`/v1/iam/organizations/{id}/units`) na
    /// organização da conversa. Ausente com `member_id` = só troca o atendente
    /// e a equipe fica.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit_id: Nullable<String>,
}

impl AssignConversationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            member_id: Nullable::Absent,
            unit_id: Nullable::Absent,
        }
    }

    /// Preenche `member_id`.
    #[must_use]
    #[inline]
    pub fn member_id(mut self, member_id: impl Into<Nullable<String>>) -> Self {
        self.member_id = member_id.into();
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

/// Um disparo: uma regra numa interação (o turno do bot).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BotFiring {
    /// A conexão que recebeu.
    pub connection_id: String,
    /// Quando abriu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Quando terminou (RFC3339). `null` enquanto está aberto.
    pub finished_at: Option<DateTime<Utc>>,
    /// Identidade (Snowflake em texto).
    pub id: String,
    /// A interação no Social.
    pub interaction_id: String,
    /// `none` ou `ai`: o próximo passo que a regra pedia.
    pub next_step: String,
    /// Desfecho da resposta privada (`sent`, `replayed`, `suppressed`...).
    pub private_outcome: String,
    /// Desfecho da resposta pública. Vazio = não havia resposta pública.
    pub public_outcome: String,
    /// Por que não enviou, ou o que deu errado (`cooldown`, `suppressed`,
    /// `public:window_closed`...). Vazio no caminho feliz.
    pub reason: String,
    /// A regra (pode ter sido apagada depois).
    pub rule_id: String,
    /// `running`, `replied`, `skipped`, `failed` ou `unknown` (pode ter saído:
    /// o Social não sabe dizer).
    pub status: BotFiringStatusValue,
}

string_enum! {
    /// Situação do disparo: só documenta os valores, o fio é texto.
    pub enum BotFiringStatusValue {
        Running = "running",
        Replied = "replied",
        Skipped = "skipped",
        Failed = "failed",
        Unknown = "unknown",
    }
}

/// Página de disparos, mais novos primeiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BotFiringsPage {
    /// Os disparos da regra.
    pub items: Vec<BotFiring>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for BotFiringsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BotFiringsPage {
    type Item = BotFiring;
    fn into_items(self) -> Vec<BotFiring> {
        self.items
    }
}

string_enum! {
    /// Como as palavras-chave casam.
    pub enum BotKeywordMatchValue {
        Any = "any",
        All = "all",
    }
}

string_enum! {
    /// O que vem depois da resposta do bot.
    pub enum BotNextStepValue {
        None = "none",
        Ai = "ai",
    }
}

string_enum! {
    /// Em que posts a regra vale.
    pub enum BotPostScopeValue {
        All = "all",
        Specific = "specific",
    }
}

/// Uma regra do Chat Bot, como volta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BotRule {
    /// Conexões do Social em que a regra responde. Vazio = todas as contas;
    /// a tela mostra o nome de cada uma pelo `GET /social/connections`.
    pub connection_ids: Vec<String>,
    /// Intervalo por pessoa, em minutos.
    pub cooldown_minutes: i32,
    /// Quando nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Identidade (Snowflake em texto).
    pub id: String,
    /// `any` ou `all`.
    pub keyword_match: String,
    /// Palavras ou frases, como foram escritas.
    pub keywords: Vec<String>,
    /// Nome interno.
    pub name: String,
    /// `none` ou `ai`.
    pub next_step: String,
    /// Ids dos posts, com `specific`.
    pub post_ids: Vec<String>,
    /// `all` ou `specific`.
    pub post_scope: String,
    /// Ordem de avaliação (menor primeiro).
    pub priority: i32,
    /// A mensagem direta a quem comentou.
    pub private_reply: String,
    /// A resposta no post. Vazio = não responde em público.
    pub public_reply: String,
    /// `paused` ou `active`.
    pub status: BotRuleStatusValue,
    /// `comment`.
    pub trigger: String,
    /// Última alteração (RFC3339).
    pub updated_at: DateTime<Utc>,
}

/// Os campos editáveis de uma regra: o corpo do `POST` e do `PUT`.
///
/// O `PUT` substitui TODOS os campos: campo ausente vale o padrão do contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BotRuleDraft {
    /// Ids das conexões do Social em que a regra responde (até 20). Ausente ou
    /// vazio = todas as contas da organização. O `PUT` troca a lista inteira:
    /// quem só liga ou pausa reenvia a que leu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection_ids: Option<Vec<String>>,
    /// Intervalo mínimo, em minutos, entre dois disparos desta regra para a
    /// mesma pessoa (1 a 10080). Ausente ou 0 = o padrão (1440).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooldown_minutes: Option<i32>,
    /// `any` (padrão: basta uma) ou `all` (todas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyword_match: Option<BotKeywordMatchValue>,
    /// Palavras ou frases (até 20, cada uma até 60 caracteres). Casam sem
    /// acento e sem caixa, por palavra inteira ou frase inteira. Vazio =
    /// qualquer comentário casa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    /// Nome interno da regra (1 a 80 caracteres).
    pub name: String,
    /// `none` (padrão) ou `ai` (a I.A. continua a conversa na DM).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_step: Option<BotNextStepValue>,
    /// Ids dos posts no provider: 1 a 50 com `specific`, vazio com `all`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_ids: Option<Vec<String>>,
    /// `all` (padrão) ou `specific`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_scope: Option<BotPostScopeValue>,
    /// Ordem de avaliação (1 a 10000, menor primeiro). Ausente ou 0 = o padrão
    /// (100). Só a primeira regra que casa dispara.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    /// A mensagem direta a quem comentou (1 a 2200 caracteres).
    pub private_reply: String,
    /// A resposta no próprio post (até 2200). Vazio = não responde em público.
    /// Só sai depois de a resposta privada sair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_reply: Option<String>,
    /// `paused` (padrão) ou `active`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<BotRuleStatusValue>,
    /// O fato escutado. Primeira versão: `comment`.
    pub trigger: BotTriggerValue,
}

impl BotRuleDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        name: impl Into<String>,
        private_reply: impl Into<String>,
        trigger: BotTriggerValue,
    ) -> Self {
        Self {
            name: name.into(),
            private_reply: private_reply.into(),
            trigger,
            connection_ids: None,
            cooldown_minutes: None,
            keyword_match: None,
            keywords: None,
            next_step: None,
            post_ids: None,
            post_scope: None,
            priority: None,
            public_reply: None,
            status: None,
        }
    }

    /// Preenche `connection_ids`.
    #[must_use]
    #[inline]
    pub fn connection_ids(
        mut self,
        connection_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.connection_ids = Some(connection_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `cooldown_minutes`.
    #[must_use]
    #[inline]
    pub fn cooldown_minutes(mut self, cooldown_minutes: i32) -> Self {
        self.cooldown_minutes = Some(cooldown_minutes);
        self
    }

    /// Preenche `keyword_match`.
    #[must_use]
    #[inline]
    pub fn keyword_match(mut self, keyword_match: BotKeywordMatchValue) -> Self {
        self.keyword_match = Some(keyword_match);
        self
    }

    /// Preenche `keywords`.
    #[must_use]
    #[inline]
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = Some(keywords.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `next_step`.
    #[must_use]
    #[inline]
    pub fn next_step(mut self, next_step: BotNextStepValue) -> Self {
        self.next_step = Some(next_step);
        self
    }

    /// Preenche `post_ids`.
    #[must_use]
    #[inline]
    pub fn post_ids(mut self, post_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.post_ids = Some(post_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `post_scope`.
    #[must_use]
    #[inline]
    pub fn post_scope(mut self, post_scope: BotPostScopeValue) -> Self {
        self.post_scope = Some(post_scope);
        self
    }

    /// Preenche `priority`.
    #[must_use]
    #[inline]
    pub fn priority(mut self, priority: i32) -> Self {
        self.priority = Some(priority);
        self
    }

    /// Preenche `public_reply`.
    #[must_use]
    #[inline]
    pub fn public_reply(mut self, public_reply: impl Into<String>) -> Self {
        self.public_reply = Some(public_reply.into());
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: BotRuleStatusValue) -> Self {
        self.status = Some(status);
        self
    }
}

string_enum! {
    /// Situação da regra.
    pub enum BotRuleStatusValue {
        Paused = "paused",
        Active = "active",
    }
}

/// Página de regras, na ordem de avaliação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BotRulesPage {
    /// As regras da organização, na ordem em que são avaliadas.
    pub items: Vec<BotRule>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for BotRulesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BotRulesPage {
    type Item = BotRule;
    fn into_items(self) -> Vec<BotRule> {
        self.items
    }
}

/// O corpo do teste de texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BotTestBody {
    /// A conta simulada (id da conexão). Ausente ou vazio = nenhuma conta:
    /// regra presa a contas não casa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub connection_id: Nullable<String>,
    /// O fato simulado. Primeira versão: `comment`.
    pub kind: BotTriggerValue,
    /// O post, no provider. Ausente ou vazio = nenhum post: regra de posts
    /// escolhidos não casa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub provider_media_id: Nullable<String>,
    /// O texto de exemplo, como a pessoa comentaria (1 a 2200 caracteres).
    pub text: String,
}

impl BotTestBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: BotTriggerValue, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            connection_id: Nullable::Absent,
            provider_media_id: Nullable::Absent,
        }
    }

    /// Preenche `connection_id`.
    #[must_use]
    #[inline]
    pub fn connection_id(mut self, connection_id: impl Into<Nullable<String>>) -> Self {
        self.connection_id = connection_id.into();
        self
    }

    /// Preenche `provider_media_id`.
    #[must_use]
    #[inline]
    pub fn provider_media_id(mut self, provider_media_id: impl Into<Nullable<String>>) -> Self {
        self.provider_media_id = provider_media_id.into();
        self
    }
}

/// O que o bot faria com o texto de exemplo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BotTestResult {
    /// Uma regra pausada que casa e passaria na frente de `rule` (ou seria a
    /// única) se estivesse ligada; `null` quando ligar as pausadas não mudaria
    /// o resultado.
    pub paused_rule: Option<BotRule>,
    /// A regra que dispararia hoje; `null` = nenhuma regra ligada casa.
    pub rule: Option<BotRule>,
}

string_enum! {
    /// O fato que a regra escuta. Primeira versão: só comentário.
    pub enum BotTriggerValue {
        Comment = "comment",
    }
}

/// O que o provider desta conexão sabe fazer.
///
/// ⚠️ Viaja **declarada**, nunca presumida pela tela. Nenhum provider faz tudo,
/// e descobrir a falta no meio de um envio produz erro genérico em vez de recusa
/// nomeada: o atendente veria "falhou" onde a resposta é "este canal não manda
/// anexo".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CapabilitiesDto {
    /// Comentário público (Instagram).
    pub comments: bool,
    /// Emite recibo de leitura no provider (o "visto" azul).
    pub mark_read: bool,
    /// Publica no feed e em Stories (Instagram).
    pub publish: bool,
    /// Reage a uma mensagem com emoji.
    pub reactions: bool,
    /// Consultar se um identificador existe antes do primeiro toque.
    pub recipient_lookup: bool,
    /// Manda anexo.
    pub send_media: bool,
    /// Manda texto. Falso não existe hoje em nenhum provider, e existe como
    /// campo porque um provider futuro pode ser só de leitura.
    pub send_text: bool,
    /// Envio fora da janela por template aprovado (só o oficial).
    pub templates: bool,
    /// Mostra "digitando" antes de enviar.
    pub typing_indicator: bool,
}

/// Corpo do fim do cadastro do WhatsApp pela Meta: o que a
/// janela devolveu ao navegador. O serviço não acredita em nenhum dos ids.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompleteWhatsappSignupBody {
    /// O código que a janela devolveu.
    pub code: String,
    /// O número criado ou escolhido.
    pub phone_number_id: String,
    /// O WABA criado ou escolhido.
    pub waba_id: String,
}

impl CompleteWhatsappSignupBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        phone_number_id: impl Into<String>,
        waba_id: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            phone_number_id: phone_number_id.into(),
            waba_id: waba_id.into(),
        }
    }
}

/// O corpo de `PUT /v1/social/connections/{id}/ai-agent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ConnectionAgentBody {
    /// O agente; `null` tira o agente da conexão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub agent_id: Nullable<String>,
    /// A grade do número; ausente ou `null` = vale a do agente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub schedule: Nullable<AgentSchedule>,
}

impl ConnectionAgentBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            agent_id: Nullable::Absent,
            schedule: Nullable::Absent,
        }
    }

    /// Preenche `agent_id`.
    #[must_use]
    #[inline]
    pub fn agent_id(mut self, agent_id: impl Into<Nullable<String>>) -> Self {
        self.agent_id = agent_id.into();
        self
    }

    /// Preenche `schedule`.
    #[must_use]
    #[inline]
    pub fn schedule(mut self, schedule: impl Into<Nullable<AgentSchedule>>) -> Self {
        self.schedule = schedule.into();
        self
    }
}

/// O agente de uma conexão do Social.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionAiAgent {
    /// A conexão.
    pub connection_id: String,
    /// A ligação; `null` = sem agente.
    pub link: Option<AgentLink>,
}

/// Uma conexão social do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionDto {
    /// A escala sobe sozinha até o teto do cliente. Falso = o teto vale desde
    /// o primeiro dia, sem a subida que protege o número.
    pub auto_warmup: bool,
    /// O que este provider sabe fazer. Ausente só em resposta truncada.
    pub capabilities: Option<CapabilitiesDto>,
    /// Teto de abordagem fria do cliente, no mesmo sentido. Nunca passa do
    /// teto total, mesmo gravado maior.
    pub cold_cap_override: Option<i32>,
    /// Falhas consecutivas desde o último sucesso. Zera a cada envio aceito, e é
    /// o contador que abre o disjuntor quando estoura.
    pub consecutive_failures: i32,
    /// Cadastro da conexão (RFC3339). ⚠️ **Não** é de onde o aquecimento conta.
    pub created_at: DateTime<Utc>,
    /// Teto total do cliente. Com `auto_warmup`, é o máximo até
    /// onde a escala sobe (ausente = o topo da escala); sem, vale direto
    /// (ausente = o degrau). O teto **efetivo** de hoje está em `quota.sent_cap`.
    pub daily_cap_override: Option<i32>,
    /// Como a pessoa reconhece a conta: número formatado (`+55 11 91212-9388`)
    /// na Cloud API e no WhatsApp pelo aparelho, `@perfil` no Instagram, nome da
    /// Página no Facebook. Vazio enquanto o serviço não leu na Meta: mostre o
    /// nome da rede.
    pub display_identifier: String,
    /// Quando a credencial do provider vence (RFC3339). É o que deixa
    /// a tela avisar "vence em 5 dias" antes de a conexão cair em
    /// `reauth_required`. `null` = não vence (sessão do não oficial, token de
    /// usuário do sistema) ou ainda não conferida.
    pub expires_at: Option<DateTime<Utc>>,
    /// Meta de primeira resposta em minutos. Ausente = a meta
    /// padrão do painel de SLA (15 minutos).
    pub first_response_target_minutes: Option<i32>,
    /// Snowflake como string: `u64` não sobrevive ao JSON de cliente JS sem
    /// perda de precisão.
    pub id: String,
    /// Minutos sem mensagem para a conversa ser resolvida sozinha.
    /// Ausente = nunca. Só existe em `attendance`, e nunca fecha conversa em
    /// que o cliente espera resposta.
    pub idle_close_minutes: Option<i32>,
    /// Rótulo de gente ("Comercial 1", "Suporte").
    pub label: String,
    /// Momento do pareamento (RFC3339). É daqui que o aquecimento conta, e não
    /// de `created_at`: um número cadastrado há um mês e pareado ontem está no
    /// ar há um dia. `null` enquanto nunca pareou.
    pub linked_at: Option<DateTime<Utc>>,
    /// Os usos que este provider consegue cumprir: as opções da tela.
    pub offered_usages: Vec<SocialConnectionUsage>,
    /// Vazio = escopo do tenant inteiro.
    pub organization_id: String,
    /// Até quando o disjuntor segura a conexão (RFC3339). `null` = solta.
    pub paused_until: Option<DateTime<Utc>>,
    /// `whatsapp_cloud` | `whatsapp_baileys` | `instagram` | `facebook_page` | `instagram_session` | `telegram`.
    pub provider: SocialProvider,
    /// E.164 no WhatsApp, id da conta no Instagram. Vazio enquanto `pending`:
    /// só o pareamento revela qual número é.
    pub provider_identifier: String,
    /// Cota de hoje. Ausente quando a conexão nunca pareou.
    pub quota: Option<DailyQuotaDto>,
    /// Modo de atendimento: `simple` (inbox sem fila) ou
    /// `attendance` (fila, atribuição e conversa resolvida que volta para a
    /// fila quando o cliente escreve de novo).
    pub service_mode: SocialServiceMode,
    /// `pending` | `linking` | `connected` | `paused` | `tripped` |
    /// `disconnected` | `reauth_required`.
    ///
    /// ⚠️ `paused` e `tripped` são estados diferentes: pausa é decisão de gente,
    /// disjuntor é castigo automático depois de falhas seguidas.
    pub status: SocialConnectionStatus,
    /// Causa da última transição, em texto de gente. É o que a tela mostra
    /// quando o número para.
    pub status_reason: String,
    /// Fuso IANA da conexão. Manda no corte do dia da cota.
    pub timezone: String,
    /// Última alteração (RFC3339).
    pub updated_at: DateTime<Utc>,
    /// Para que a conta serve: a ferramenta sem o uso não enxerga
    /// a conta.
    pub usages: Vec<SocialConnectionUsage>,
    /// Quando os usos mudaram pela última vez. `null` = nunca mudaram desde o
    /// cadastro.
    pub usages_updated_at: Option<String>,
    /// Id de quem mudou os usos pela última vez. Vazio = nunca mudaram.
    pub usages_updated_by: String,
    /// Subir um degrau ainda muda algum teto de hoje (o teto do cliente não foi
    /// alcançado nos dois).
    pub warmup_climbing: bool,
    /// Último dia (YYYY-MM-DD, fuso da conexão) em que o aquecimento foi
    /// avaliado. Vazio = nunca. Diz se o degrau está parado por decisão ou por
    /// falta de avaliação.
    pub warmup_evaluated_day: String,
}

/// Uma transição de status, com a causa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionEventDto {
    /// Conexão que mudou de estado.
    pub connection_id: String,
    /// Estado anterior.
    pub from_status: SocialConnectionStatus,
    /// Id da transição.
    pub id: String,
    /// Quando aconteceu (RFC3339).
    pub occurred_at: DateTime<Utc>,
    /// Causa, em texto de gente. É o campo que responde "por que este número
    /// parou" meses depois, quando o log já expirou.
    pub reason: String,
    /// Estado novo.
    pub to_status: SocialConnectionStatus,
}

/// Página de transições.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionEventsPageDto {
    /// Transições, mais recentes primeiro.
    pub items: Vec<ConnectionEventDto>,
    /// Cursor **opaco** da próxima página; vazio quando acabou. O cliente
    /// devolve o que recebeu e nunca o monta.
    pub next_page_token: String,
}

impl crate::Page for ConnectionEventsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ConnectionEventsPageDto {
    type Item = ConnectionEventDto;
    fn into_items(self) -> Vec<ConnectionEventDto> {
        self.items
    }
}

/// A saúde de um dia, como ficou gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionHealthDayDto {
    /// Dia avaliado (YYYY-MM-DD), no fuso da conexão.
    pub day: NaiveDate,
    /// `promoted` | `held` | `demoted` | `no_data`.
    pub decision: SocialWarmupDecision,
    /// Degrau depois da avaliação.
    pub level_after: i32,
    /// Degrau antes da avaliação.
    pub level_before: i32,
    /// Por quê, em texto de gente.
    pub reason: String,
}

/// Página da saúde diária.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionHealthPageDto {
    /// Dias avaliados, do mais novo para o mais antigo.
    pub items: Vec<ConnectionHealthDayDto>,
    /// Cursor **opaco** da próxima página; vazio quando acabou.
    pub next_page_token: String,
}

impl crate::Page for ConnectionHealthPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ConnectionHealthPageDto {
    type Item = ConnectionHealthDayDto;
    fn into_items(self) -> Vec<ConnectionHealthDayDto> {
        self.items
    }
}

/// Página de conexões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectionsPageDto {
    /// Conexões do escopo.
    pub items: Vec<ConnectionDto>,
    /// Cursor **opaco** da próxima página; vazio quando acabou. O cliente
    /// devolve o que recebeu e nunca o monta.
    pub next_page_token: String,
}

impl crate::Page for ConnectionsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ConnectionsPageDto {
    type Item = ConnectionDto;
    fn into_items(self) -> Vec<ConnectionDto> {
        self.items
    }
}

/// Quem está do outro lado, dentro de **um** provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContactDto {
    /// A foto de perfil: id do arquivo no cofre, baixado pelas
    /// rotas `/v1/archive/**` com a sessão de quem vê. `null` = sem foto, ou
    /// ainda não buscada; a tela mostra a inicial.
    pub avatar_file_id: Option<String>,
    /// Primeira vez que esta pessoa apareceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Nome do perfil. Pode estar vazio, e vazio é comum.
    pub display_name: String,
    /// Id do contato **dentro deste provider**.
    pub id: String,
    /// E.164 no WhatsApp, id da conta no Instagram.
    pub identifier: String,
    /// `person` ou `group`. No grupo, `identifier` é o JID do
    /// grupo (`...@g.us`), `display_name` é o assunto dele, e quem falou vem
    /// em cada mensagem (`author_*`).
    pub kind: SocialContactKind,
    /// Espelho de conveniência da lista de bloqueio, para a tela não consultar
    /// duas coleções por linha do inbox. ⚠️ A **verdade** é `/v1/social/
    /// suppressions`: quando os dois divergirem, manda a supressão, porque é ela
    /// que sobrevive à reimportação do contato.
    pub opted_out: bool,
    /// A pessoa do cadastro ligada a este contato, lida em
    /// `/v1/persons/{id}`. `null` = ainda não ligada.
    pub person_id: Option<String>,
    /// O nome da pessoa ligada, como está no cadastro agora. É o
    /// nome a mostrar no lugar de `display_name`. `null` = não ligada, ou o
    /// cadastro não respondeu a tempo (a tela usa `display_name`).
    pub person_name: Option<String>,
    /// `whatsapp_cloud` | `whatsapp_baileys` | `instagram` | `facebook_page` | `instagram_session` | `telegram`.
    pub provider: SocialProvider,
}

/// Uma conversa do inbox.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConversationDto {
    /// Quando QUEM PEDE arquivou a conversa (RFC3339). `null` = na
    /// caixa dele. Pessoal: o colega continua vendo. Mensagem nova não tira
    /// do arquivo.
    pub archived_at: Option<DateTime<Utc>>,
    /// Membro que atende. Vazio = na fila (a da equipe, com
    /// `assigned_unit_id`).
    pub assigned_member_id: String,
    /// Equipe que atende (unidade do IAM). `null` = fila geral.
    pub assigned_unit_id: Option<String>,
    /// Desde quando o contato espera resposta (RFC3339). `null` = ninguém
    /// espera. É por este campo que se mede o SLA de primeira resposta.
    pub awaiting_since: Option<DateTime<Utc>>,
    /// Por qual conexão ela acontece.
    pub connection_id: String,
    /// Quem está do outro lado.
    pub contact: Option<ContactDto>,
    /// Quando a conversa nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id da conversa.
    pub id: String,
    /// Quando alguém ignorou a conversa para a equipe toda (RFC3339): sai da caixa de todos e aparece nas arquivadas de cada um.
    /// `null` = não ignorada.
    pub ignored_at: Option<DateTime<Utc>>,
    /// Membro que ignorou. `null` sem ignorar, ou ignorada sem membro.
    pub ignored_by_member_id: Option<String>,
    /// As etiquetas aplicadas.
    pub labels: Vec<LabelDto>,
    /// Última mensagem **recebida** (RFC3339). É o que abre a janela de 24h do
    /// provider oficial. `null` = nada recebido ainda.
    pub last_inbound_at: Option<DateTime<Utc>>,
    /// Última mensagem em qualquer direção (RFC3339). É o que ordena o inbox: a
    /// conversa em que só nós falamos hoje ainda se mexeu hoje. `null` = sem
    /// mensagem.
    pub last_message_at: Option<DateTime<Utc>>,
    /// A conversa está silenciada para quem pede: sem som e fora
    /// do contador. Já considera o prazo: vencido, sai `false`.
    pub muted: bool,
    /// Até quando o silêncio vale (RFC3339). `null` com `muted` = para sempre.
    pub muted_until: Option<DateTime<Utc>>,
    /// Quando foi encerrada (RFC3339). `null` enquanto está aberta.
    pub resolved_at: Option<DateTime<Utc>>,
    /// `open` ou `resolved`.
    pub status: SocialConversationStatus,
    /// Quantas recebidas ainda não foram marcadas como lidas.
    pub unread_count: i32,
    /// Quando a janela do provider fecha (RFC3339). `null` = o provider não tem
    /// janela. **Materializada**, não recalculada na tela: a regra é do provider
    /// e muda com ele.
    pub window_expires_at: Option<DateTime<Utc>>,
}

/// Página do inbox.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConversationsPageDto {
    /// Conversas, a que se mexeu por último primeiro.
    pub items: Vec<ConversationDto>,
    /// Cursor **opaco** da próxima página; vazio quando acabou. O cliente
    /// devolve o que recebeu e nunca o monta.
    pub next_page_token: String,
}

impl crate::Page for ConversationsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ConversationsPageDto {
    type Item = ConversationDto;
    fn into_items(self) -> Vec<ConversationDto> {
        self.items
    }
}

/// Corpo de criação de conexão.
///
/// ⚠️ Os tetos do dia **não** entram no cadastro: eram aceitos e
/// ignorados. A rota deles é `PUT connections/{id}/caps`, e o campo mandado
/// aqui é recusado como desconhecido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateConnectionBody {
    /// Rótulo de gente (1-120 caracteres).
    pub label: String,
    /// Dono da conexão: só pode repetir a organização da
    /// requisição (outra, ou uma qualquer numa sessão sem organização, é
    /// recusada com `422`). Ausente = a organização da requisição. Cadastrar
    /// noutra organização é trocar de organização pelo cabeçalho
    /// `X-Organization-Id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// `whatsapp_cloud` | `whatsapp_baileys` | `instagram` | `facebook_page` | `instagram_session` | `telegram`.
    pub provider: SocialProvider,
    /// Proxy de saída. Existe para vários números não saírem pelo mesmo IP.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub proxy_url: Nullable<String>,
    /// Fuso IANA. Ausente = `America/Sao_Paulo`.
    ///
    /// ⚠️ Fuso desconhecido é **recusado**, não substituído em silêncio: o corte
    /// do dia da cota depende dele, e um default silencioso zeraria a cota na
    /// hora errada sem nada apontar para o fuso.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub timezone: Nullable<String>,
    /// Para que a conta serve: ao menos um, e só os que o
    /// provider oferece (`offered_usages`). Faltando, o serviço recusa com `422`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usages: Option<Vec<SocialConnectionUsage>>,
}

impl CreateConnectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>, provider: SocialProvider) -> Self {
        Self {
            label: label.into(),
            provider,
            organization_id: Nullable::Absent,
            proxy_url: Nullable::Absent,
            timezone: Nullable::Absent,
            usages: None,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `proxy_url`.
    #[must_use]
    #[inline]
    pub fn proxy_url(mut self, proxy_url: impl Into<Nullable<String>>) -> Self {
        self.proxy_url = proxy_url.into();
        self
    }

    /// Preenche `timezone`.
    #[must_use]
    #[inline]
    pub fn timezone(mut self, timezone: impl Into<Nullable<String>>) -> Self {
        self.timezone = timezone.into();
        self
    }

    /// Preenche `usages`.
    #[must_use]
    #[inline]
    pub fn usages(
        mut self,
        usages: impl IntoIterator<Item = impl Into<SocialConnectionUsage>>,
    ) -> Self {
        self.usages = Some(usages.into_iter().map(Into::into).collect());
        self
    }
}

/// A pessoa a criar a partir do contato.
///
/// Com `Validate` desde o: era o único corpo do módulo sem teto,
/// e o nome ia inteiro até o serviço antes de alguém medir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateContactPersonBody {
    /// Nome de exibição. Ausente ou vazio = o nome do perfil do contato. O
    /// limite de 200 caracteres é do serviço; aqui só o teto de transporte.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub display_name: Nullable<String>,
    /// `individual` ou `legal`, como no cadastro de pessoas.
    pub person_type: SocialPersonType,
}

impl CreateContactPersonBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(person_type: SocialPersonType) -> Self {
        Self {
            person_type,
            display_name: Nullable::Absent,
        }
    }

    /// Preenche `display_name`.
    #[must_use]
    #[inline]
    pub fn display_name(mut self, display_name: impl Into<Nullable<String>>) -> Self {
        self.display_name = display_name.into();
        self
    }
}

/// Corpo da criação de etiqueta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateLabelBody {
    /// Cor em `#rrggbb`.
    pub color: String,
    /// Nome que aparece na tela (1-40 caracteres).
    pub name: String,
}

impl CreateLabelBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(color: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            color: color.into(),
            name: name.into(),
        }
    }
}

/// A cota do dia de uma conexão.
///
/// São **duas contas independentes**, e o envio só sai quando as duas comportam.
/// A separação existe porque limitam riscos diferentes: responder quem procurou
/// você não queima o número, abordar estranho queima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DailyQuotaDto {
    /// Teto de abordagem fria do dia. Sempre bem menor que o total: é o número
    /// que de fato queima um chip.
    pub cold_cap: i32,
    /// Primeiro contato com quem nunca falou com este tenant.
    /// Quantas foram abordagem fria hoje.
    pub cold_count: i32,
    /// Dia da apuração (YYYY-MM-DD) **no fuso da conexão**, nunca no do
    /// servidor. Um chip de Manaus que virasse o dia em UTC teria a cota zerada
    /// três horas cedo, e o sintoma seria "o número para de enviar de noite".
    pub day: NaiveDate,
    /// Teto total do dia. Vem da escala de aquecimento, salvo sobreposição
    /// explícita no cadastro da conexão.
    pub sent_cap: i32,
    /// Quantas saíram hoje, de qualquer tipo.
    pub sent_count: i32,
    /// Quanto de `sent_count` foi tráfego de aquecimento ativo, e não conversa
    /// do cliente.
    ///
    /// ⚠️ Está **dentro** de `sent_count`, e não somado a ele: o provider não
    /// distingue, e o aquecimento gasta cota igual. A tela honesta mostra "40 de
    /// 80, sendo 12 de aquecimento"; esconder este número faria o cliente achar
    /// que perdeu envios.
    pub warmup_count: i32,
    /// Degrau da escala de aquecimento, começando em 0.
    pub warmup_level: i32,
}

/// Registro na linha do tempo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntryBody {
    /// Texto.
    pub body: String,
    /// `note` (interna) ou `reply` (resposta dada ao cliente; a primeira marca
    /// a primeira resposta do prazo).
    pub kind: HelpdeskEntryInputKind,
}

impl EntryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>, kind: HelpdeskEntryInputKind) -> Self {
        Self {
            body: body.into(),
            kind,
        }
    }
}

/// Corpo do fim do login: só o bilhete que a volta da Meta
/// pôs na URL da tela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinishMetaLoginBody {
    /// O bilhete de `&ticket=`, como veio. Vale uma vez, por até 10 minutos, e
    /// só para a sessão de quem abriu o login.
    pub ticket: String,
}

impl FinishMetaLoginBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ticket: impl Into<String>) -> Self {
        Self {
            ticket: ticket.into(),
        }
    }
}

/// Artigo da base de conhecimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskArticleDto {
    /// Conteúdo do artigo.
    pub body: String,
    /// Categoria; `null` quando não classificado.
    pub category_id: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que criou; `null` quando foi o sistema.
    pub created_by_member_id: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Quando foi publicado (RFC 3339); `null` enquanto rascunho.
    pub published_at: Option<DateTime<Utc>>,
    /// Estado. Valores: `draft`, `published`.
    pub status: HelpdeskArticleStatus,
    /// Título.
    pub title: String,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Membro da última alteração; `null` quando foi o sistema.
    pub updated_by_member_id: Option<String>,
}

/// Página de `HelpdeskArticleDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskArticlePageDto {
    /// Os itens desta página.
    pub items: Vec<HelpdeskArticleDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HelpdeskArticlePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HelpdeskArticlePageDto {
    type Item = HelpdeskArticleDto;
    fn into_items(self) -> Vec<HelpdeskArticleDto> {
        self.items
    }
}

string_enum! {
    /// Estado do artigo da base: só documenta os valores, o fio é
    /// texto.
    pub enum HelpdeskArticleStatus {
        Draft = "draft",
        Published = "published",
    }
}

/// Categoria de chamado, com o prazo que ela dá.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskCategoryBody {
    /// Inativa some do formulário de abertura e continua nos chamados antigos.
    /// Ausente = ativa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub active: Nullable<bool>,
    /// Prazo da primeira resposta em minutos. Ausente ou 0 = sem prazo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub first_response_minutes: Nullable<i32>,
    /// Nome, único no tenant sem diferenciar caixa.
    pub name: String,
    /// Prazo da solução em minutos. Ausente ou 0 = sem prazo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub resolution_minutes: Nullable<i32>,
}

impl HelpdeskCategoryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            active: Nullable::Absent,
            first_response_minutes: Nullable::Absent,
            resolution_minutes: Nullable::Absent,
        }
    }

    /// Preenche `active`.
    #[must_use]
    #[inline]
    pub fn active(mut self, active: impl Into<Nullable<bool>>) -> Self {
        self.active = active.into();
        self
    }

    /// Preenche `first_response_minutes`.
    #[must_use]
    #[inline]
    pub fn first_response_minutes(
        mut self,
        first_response_minutes: impl Into<Nullable<i32>>,
    ) -> Self {
        self.first_response_minutes = first_response_minutes.into();
        self
    }

    /// Preenche `resolution_minutes`.
    #[must_use]
    #[inline]
    pub fn resolution_minutes(mut self, resolution_minutes: impl Into<Nullable<i32>>) -> Self {
        self.resolution_minutes = resolution_minutes.into();
        self
    }
}

/// Categoria de chamado, com os prazos de atendimento (SLA).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskCategoryDto {
    /// `false` = inativada; some das escolhas, mas os chamados antigos a mantêm.
    pub active: bool,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Prazo da primeira resposta, em minutos; `null` = sem prazo.
    pub first_response_minutes: Option<i32>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Nome de exibição.
    pub name: String,
    /// Prazo da resolução, em minutos; `null` = sem prazo.
    pub resolution_minutes: Option<i32>,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Lista completa de `HelpdeskCategoryDto` (sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskCategoryListDto {
    /// Os itens.
    pub items: Vec<HelpdeskCategoryDto>,
}

string_enum! {
    /// Tipo do registro que a pessoa escreve na linha do tempo: só
    /// documenta os valores, o fio é texto.
    pub enum HelpdeskEntryInputKind {
        Note = "note",
        Reply = "reply",
    }
}

string_enum! {
    /// Tipo da entrada do histórico do chamado: só documenta os
    /// valores, o fio é texto.
    pub enum HelpdeskEntryKind {
        Note = "note",
        Reply = "reply",
        Status = "status",
        Assignment = "assignment",
        Category = "category",
        Priority = "priority",
        Satisfaction = "satisfaction",
    }
}

/// Chamado de atendimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskTicketDto {
    /// Membro responsável; `null` quando ninguém assumiu.
    pub assigned_member_id: Option<String>,
    /// Arquivos do Files anexados na abertura, na ordem em que vieram. Vazio
    /// = sem anexo. Baixar pelo Files (`GET /v1/archive/files/{id}`).
    pub attachment_file_ids: Vec<String>,
    /// Categoria; `null` quando não classificado.
    pub category_id: Option<String>,
    /// Quando foi fechado (RFC 3339); `null` enquanto não fechado.
    pub closed_at: Option<DateTime<Utc>>,
    /// Contato solicitante; `null` quando não identificado.
    pub contact_id: Option<String>,
    /// Conversa de origem na caixa de entrada; `null` quando o chamado não nasceu de uma.
    pub conversation_id: Option<String>,
    /// Membro que abriu o chamado; `null` quando foi o cliente ou o sistema.
    pub created_by_member_id: Option<String>,
    /// Descrição; `null` quando não há.
    pub description: Option<String>,
    /// Quando houve a primeira resposta (RFC 3339); `null` enquanto não houve.
    pub first_responded_at: Option<DateTime<Utc>>,
    /// Prazo da primeira resposta estourado, calculado no momento da leitura.
    pub first_response_breached: bool,
    /// Prazo da primeira resposta (RFC 3339); `null` sem SLA.
    pub first_response_due_at: Option<DateTime<Utc>>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Quando o chamado foi aberto (RFC 3339).
    pub opened_at: DateTime<Utc>,
    /// Organização dona do registro (Snowflake).
    pub organization_id: Option<String>,
    /// Prioridade. Valores: `low`, `normal`, `high`, `urgent`.
    pub priority: String,
    /// Protocolo legível do chamado, para o cliente citar.
    pub protocol: String,
    /// Contato do solicitante (e-mail ou telefone); `null` quando não informado.
    pub requester_contact: Option<String>,
    /// Nome do solicitante; `null` quando não informado.
    pub requester_name: Option<String>,
    /// Prazo da resolução estourado, calculado no momento da leitura.
    pub resolution_breached: bool,
    /// Prazo da resolução (RFC 3339); `null` sem SLA.
    pub resolution_due_at: Option<DateTime<Utc>>,
    /// Quando foi resolvido (RFC 3339); `null` enquanto não resolvido.
    pub resolved_at: Option<DateTime<Utc>>,
    /// Avaliação do atendimento (1 a 5); `null` sem avaliação.
    pub satisfaction: Option<i32>,
    /// Comentário da avaliação; `null` quando não há.
    pub satisfaction_comment: Option<String>,
    /// Estado. Valores: `open`, `pending`, `resolved`, `closed`.
    pub status: HelpdeskTicketStatus,
    /// Assunto.
    pub subject: String,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Entrada do histórico de um chamado: nota, resposta ou mudança de campo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskTicketEntryDto {
    /// Membro autor; `null` quando foi o cliente ou o sistema.
    pub author_member_id: Option<String>,
    /// Texto da nota ou resposta; `null` nas mudanças de campo.
    pub body: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Valor anterior, nas mudanças de campo; `null` nas demais.
    pub from_value: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Tipo da entrada. Valores: `note`, `reply`, `status`, `assignment`, `category`, `priority`, `satisfaction`.
    pub kind: HelpdeskEntryKind,
    /// Chamado a que a entrada pertence.
    pub ticket_id: String,
    /// Valor novo, nas mudanças de campo; `null` nas demais.
    pub to_value: Option<String>,
}

/// Página de `HelpdeskTicketEntryDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskTicketEntryPageDto {
    /// Os itens desta página.
    pub items: Vec<HelpdeskTicketEntryDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HelpdeskTicketEntryPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HelpdeskTicketEntryPageDto {
    type Item = HelpdeskTicketEntryDto;
    fn into_items(self) -> Vec<HelpdeskTicketEntryDto> {
        self.items
    }
}

/// Resultado da abertura de um chamado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskTicketOpenedDto {
    /// `false` quando a abertura foi uma repetição e devolveu o chamado já existente.
    pub created: bool,
    /// O chamado aberto, ou o já aberto com a mesma chave de idempotência.
    pub ticket: Option<HelpdeskTicketDto>,
}

/// Página de `HelpdeskTicketDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HelpdeskTicketPageDto {
    /// Os itens desta página.
    pub items: Vec<HelpdeskTicketDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HelpdeskTicketPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HelpdeskTicketPageDto {
    type Item = HelpdeskTicketDto;
    fn into_items(self) -> Vec<HelpdeskTicketDto> {
        self.items
    }
}

string_enum! {
    /// Estado do chamado: só documenta os valores, o fio é texto.
    pub enum HelpdeskTicketStatus {
        Open = "open",
        Pending = "pending",
        Resolved = "resolved",
        Closed = "closed",
    }
}

/// O retrato de SLA da caixa de entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InboxSlaDto {
    /// Média de primeira resposta das encerradas na janela, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub avg_first_response_seconds: i64,
    /// Média de resolução das encerradas na janela, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub avg_resolution_seconds: i64,
    /// Dessas, as que já passaram do alvo de primeira resposta.
    pub breaching: i32,
    /// O alvo contra o qual `breaching` foi contado, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub first_response_target_seconds: i64,
    /// Há quantos segundos espera a mais antiga.
    #[serde(with = "crate::wire::exact")]
    pub oldest_wait_seconds: i64,
    /// Conversas encerradas na janela medida.
    pub resolved: i32,
    /// Conversas abertas com cliente esperando resposta.
    pub waiting: i32,
    /// Tamanho da janela das médias, em dias.
    pub window_days: i32,
}

/// O login pelo navegador da casa, como a tela o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstagramLoginDto {
    /// Com `failed`: `no_browser`, `browser_lost`, `browser_error`, `expired`,
    /// `canceled`, `abandoned`, `login_required`, `unavailable`,
    /// `account_in_use` (a conta já está em outra organização ou em outra
    /// conexão) ou `account_limit` (teto de contas da organização).
    pub failure: Option<SocialInstagramLoginFailure>,
    /// Altura da tela, em pixels.
    pub height: i32,
    /// A tela em JPEG (base64), só quando é mais nova que `after_seq`.
    pub jpeg_base64: Option<String>,
    /// Id do login.
    pub login_id: String,
    /// Número da tela atual; sobe a cada imagem nova.
    #[serde(with = "crate::wire::exact")]
    pub seq: i64,
    /// Com `done`, a sessão guardada.
    pub session: Option<InstagramSessionDto>,
    /// `waiting`, `running`, `saving`, `done` ou `failed`.
    pub status: SocialInstagramLoginStatus,
    /// Com `running`, em que etapa a página está: `credentials` (pede usuário
    /// e senha), `checking` (enviado, esperando), `wrong_credentials`, `code`
    /// (pede o código), `wrong_code` ou `manual` (só pela imagem). Ausente =
    /// não se sabe: usar a imagem.
    pub step: Option<SocialInstagramLoginStep>,
    /// Largura da tela, em pixels.
    pub width: i32,
}

/// Uma ação da pessoa sobre a tela do navegador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstagramLoginInputDto {
    /// Rolagem vertical, em pixels.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub dy: Nullable<i32>,
    /// A tecla: `Enter`, `Backspace`, `Tab`, `Escape`, `Delete` ou uma seta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub key: Nullable<String>,
    /// `click`, `text`, `key` ou `scroll` sobre a imagem; `credentials` (usuário
    /// em `text` e senha em `password`) ou `code` (em `text`) para o navegador
    /// preencher a página e enviar.
    pub kind: SocialInstagramLoginInputKind,
    /// A senha, com `credentials`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub password: Nullable<Secret>,
    /// O texto digitado no campo com foco; o usuário ou o código do formulário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub text: Nullable<String>,
    /// Coluna do clique, em pixels da imagem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub x: Nullable<i32>,
    /// Linha do clique, em pixels da imagem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub y: Nullable<i32>,
}

impl InstagramLoginInputDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: SocialInstagramLoginInputKind) -> Self {
        Self {
            kind,
            dy: Nullable::Absent,
            key: Nullable::Absent,
            password: Nullable::Absent,
            text: Nullable::Absent,
            x: Nullable::Absent,
            y: Nullable::Absent,
        }
    }

    /// Preenche `dy`.
    #[must_use]
    #[inline]
    pub fn dy(mut self, dy: impl Into<Nullable<i32>>) -> Self {
        self.dy = dy.into();
        self
    }

    /// Preenche `key`.
    #[must_use]
    #[inline]
    pub fn key(mut self, key: impl Into<Nullable<String>>) -> Self {
        self.key = key.into();
        self
    }

    /// Preenche `password`.
    #[must_use]
    #[inline]
    pub fn password(mut self, password: impl Into<Nullable<Secret>>) -> Self {
        self.password = password.into();
        self
    }

    /// Preenche `text`.
    #[must_use]
    #[inline]
    pub fn text(mut self, text: impl Into<Nullable<String>>) -> Self {
        self.text = text.into();
        self
    }

    /// Preenche `x`.
    #[must_use]
    #[inline]
    pub fn x(mut self, x: impl Into<Nullable<i32>>) -> Self {
        self.x = x.into();
        self
    }

    /// Preenche `y`.
    #[must_use]
    #[inline]
    pub fn y(mut self, y: impl Into<Nullable<i32>>) -> Self {
        self.y = y.into();
        self
    }
}

/// Uma conta do Instagram da organização no pool da Captação Instagram: lê
/// listas de seguidores no seu ritmo. A organização conecta até 10; sem
/// nenhuma, não compra captação. O cookie entra e nunca volta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstagramSessionDto {
    /// Quando a pessoa aceitou que a Meta pode bloquear ou restringir a conta
    /// (RFC3339).
    pub accepted_at: Option<DateTime<Utc>>,
    /// A conta do pool (a chave para trocar a sessão, reconectar e remover).
    pub account_id: Option<String>,
    /// O id numérico da conta.
    pub ig_user_id: Option<String>,
    /// `login_required`, `checkpoint_required` ou `rate_limited`.
    pub last_error: Option<SocialInstagramSessionProblem>,
    /// A última leitura de lista tentada (RFC3339).
    pub last_used_at: Option<DateTime<Utc>>,
    /// Até quando está pausada pelo limite do Instagram (RFC3339).
    pub paused_until: Option<DateTime<Utc>>,
    /// Quando foi colada (RFC3339).
    pub saved_at: Option<DateTime<Utc>>,
    /// `missing`, `active`, `paused` ou `reauth_required`.
    pub status: SocialInstagramSessionStatus,
    /// O @ da conta da sessão.
    pub username: Option<String>,
}

/// As contas do Instagram da organização, na ordem em que entraram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstagramSessionsDto {
    /// No máximo 10 (o teto de contas da organização). Vazia = nenhuma.
    pub items: Vec<InstagramSessionDto>,
}

/// Uma interação com o conteúdo publicado, com o estado da moderação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InteractionDto {
    /// O texto.
    pub body: String,
    /// Conexão em que aconteceu.
    pub connection_id: String,
    /// Quem interagiu, no identificador do provider.
    pub contact_identifier: String,
    /// Nome do perfil, quando o provider o informa.
    pub contact_name: String,
    /// Dado por tratado quando (RFC3339). `null` = ainda na fila.
    pub handled_at: Option<DateTime<Utc>>,
    /// Quem deu por tratado.
    pub handled_by_member_id: String,
    /// Escondido no provider desde quando (RFC3339). `null` = visível.
    pub hidden_at: Option<DateTime<Utc>>,
    /// Id da interação.
    pub id: String,
    /// `comment` | `poll_reply` | `direct_message` | `mention`.
    pub kind: SocialInteractionKind,
    /// Momento no provider (RFC3339).
    pub occurred_at: DateTime<Utc>,
    /// Resposta privada mandada quando (RFC3339). Preenchido, a janela acabou;
    /// `null` = nenhuma.
    pub private_replied_at: Option<DateTime<Utc>>,
    /// `whatsapp_cloud` | `whatsapp_baileys` | `instagram` | `facebook_page` | `instagram_session` | `telegram`.
    pub provider: SocialProvider,
    /// Id no provider.
    pub provider_interaction_id: String,
    /// O post em que aconteceu, no provider.
    pub provider_media_id: String,
    /// O comentário respondido, quando é resposta a outro.
    pub provider_parent_id: String,
    /// Respondido em público desde quando (RFC3339). `null` = sem resposta.
    pub replied_at: Option<DateTime<Utc>>,
}

/// Uma página da fila de comentários.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InteractionsPageDto {
    /// Os comentários, do mais novo para o mais antigo.
    pub items: Vec<InteractionDto>,
    /// Cursor **opaco** da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for InteractionsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for InteractionsPageDto {
    type Item = InteractionDto;
    fn into_items(self) -> Vec<InteractionDto> {
        self.items
    }
}

/// Etiqueta do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelDto {
    /// Cor em `#rrggbb`.
    pub color: String,
    /// Quando foi criada (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id da etiqueta.
    pub id: String,
    /// Nome que aparece na tela.
    pub name: String,
}

/// As etiquetas do tenant. Sem paginação: a tela precisa da lista inteira para
/// desenhar o filtro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelsDto {
    /// As etiquetas.
    pub items: Vec<LabelDto>,
}

/// O desafio corrente do vínculo.
///
/// ⚠️ Efêmero por construção: nunca persistido, nunca reemitido na leitura da
/// conexão. Campos vazios significam "ainda não há desafio", e a tela continua
/// perguntando.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkChallengeDto {
    /// Conexão a que este desafio pertence.
    pub connection_id: String,
    /// Quando este desafio morre (RFC3339). O front renova antes.
    pub expires_at: DateTime<Utc>,
    /// Código digitado no aparelho. Vazio quando o desafio é QR.
    pub pairing_code: String,
    /// Conteúdo do QR, para o front renderizar. Vazio quando o desafio é código.
    pub qr_payload: String,
    /// Estado da conexão no momento da consulta. É por ele que a tela sabe que o
    /// pareamento terminou, sem precisar de outro endpoint.
    pub status: SocialConnectionStatus,
}

/// Corpo da ligação do contato a uma pessoa do cadastro.
///
/// Exatamente um dos dois: `person_id` liga a uma pessoa que já existe,
/// `create` cria a pessoa com o nome dado (ou o do perfil) e o telefone do
/// contato. Desligar é `DELETE` na mesma rota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct LinkContactPersonBody {
    /// A pessoa a criar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub create: Nullable<CreateContactPersonBody>,
    /// Id da pessoa existente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub person_id: Nullable<String>,
}

impl LinkContactPersonBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            create: Nullable::Absent,
            person_id: Nullable::Absent,
        }
    }

    /// Preenche `create`.
    #[must_use]
    #[inline]
    pub fn create(mut self, create: impl Into<Nullable<CreateContactPersonBody>>) -> Self {
        self.create = create.into();
        self
    }

    /// Preenche `person_id`.
    #[must_use]
    #[inline]
    pub fn person_id(mut self, person_id: impl Into<Nullable<String>>) -> Self {
        self.person_id = person_id.into();
        self
    }
}

/// Corpo do "marcar como lida".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarkReadBody {
    /// Até esta mensagem, inclusive. Ausente = tudo o que chegou.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub message_id: Nullable<String>,
    /// Manda também o recibo de leitura ao cliente (o "visto" azul). Ausente
    /// ou falso = só limpa o não lido aqui, sem avisar o cliente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_contact: Option<bool>,
}

impl MarkReadBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            message_id: Nullable::Absent,
            notify_contact: None,
        }
    }

    /// Preenche `message_id`.
    #[must_use]
    #[inline]
    pub fn message_id(mut self, message_id: impl Into<Nullable<String>>) -> Self {
        self.message_id = message_id.into();
        self
    }

    /// Preenche `notify_contact`.
    #[must_use]
    #[inline]
    pub fn notify_contact(mut self, notify_contact: bool) -> Self {
        self.notify_contact = Some(notify_contact);
        self
    }
}

/// Quantas mensagens saíram do não lido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarkReadResultDto {
    /// Quantas mensagens saíram do não lido nesta chamada.
    pub marked: i32,
}

/// Referência de anexo. O arquivo mora no `archive`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MediaDto {
    /// Id do arquivo no `archive`. É por ele que se baixa o anexo, pelas
    /// rotas `/v1/archive/**` e com o controle de acesso de lá.
    ///
    /// **Vazio** numa mensagem recebida cuja mídia ainda está no provider:
    /// `GET /v1/social/messages/{id}/media` a traz e devolve o id preenchido.
    pub archive_file_id: String,
    /// Legenda, quando o provider a separa do corpo da mensagem.
    pub caption: String,
    /// Nome original, quando o provider o informa.
    pub file_name: String,
    /// Tipo declarado do arquivo.
    pub mime_type: String,
    /// Tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

/// Uma mensagem do fio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MessageDto {
    /// O nome do perfil de quem mandou, em grupo. `null` quando não veio.
    pub author_display_name: Option<String>,
    /// Em grupo, quem mandou a recebida: E.164, ou o id opaco do
    /// WhatsApp (`...@lid`) quando o número não veio. `null` fora de grupo.
    pub author_identifier: Option<String>,
    /// Texto. Vazio é legítimo quando a mensagem é só anexo.
    pub body: String,
    /// A reação que o contato pôs nesta mensagem, como o provider avisou.
    /// `null` = sem reação.
    pub contact_reaction: Option<String>,
    /// Quando o contato reagiu (RFC3339). `null` sem reação.
    pub contact_reaction_at: Option<DateTime<Utc>>,
    /// Conversa a que ela pertence.
    pub conversation_id: String,
    /// Quando a linha foi gravada aqui (RFC3339). Pode ser bem depois do momento
    /// no provider: entrega atrasada é normal.
    pub created_at: DateTime<Utc>,
    /// Recibo de entrega do provider (RFC3339). `null` quando o provider não dá
    /// recibo, ou quando ainda não chegou. ⚠️ Ausência **não** é falha: é
    /// ausência de informação.
    pub delivered_at: Option<DateTime<Utc>>,
    /// `inbound` | `outbound`.
    pub direction: SocialMessageDirection,
    /// Quando o contato editou a recebida pela última vez (RFC3339; hoje só
    /// o Telegram avisa). `body` já é o texto novo. `null` = nunca editada.
    pub edited_at: Option<DateTime<Utc>>,
    /// Id da mensagem.
    pub id: String,
    /// Anexo, quando houver.
    pub media: Option<MediaDto>,
    /// Quando a mensagem aconteceu no provider (RFC3339). É a hora a mostrar:
    /// numa mensagem importada do histórico, `created_at` é a importação.
    pub occurred_at: DateTime<Utc>,
    /// Quem originou o envio: `human` | `campaign` | `bot` | `ai` | `warmup` |
    /// `system` | `external` (a conta mandou pelo celular ou pelo app do
    /// provider). Vazio em recebida e no envio anterior a este campo.
    pub origin: String,
    /// A reação da conexão a esta mensagem, posta pela tela.
    /// `null` = sem reação.
    pub our_reaction: Option<String>,
    /// Quando a nossa reação foi posta (RFC3339). `null` sem reação.
    pub our_reaction_at: Option<DateTime<Utc>>,
    /// Membro que pôs a nossa reação. `null` sem reação, ou posta sem membro.
    pub our_reaction_member_id: Option<String>,
    /// `pending` | `accepted` | `rejected` | `unknown`. A tela não
    /// pode oferecer "tentar de novo" aqui, porque tentar manda duas vezes e
    /// quem lê as duas é o cliente do nosso cliente.
    pub outcome: SocialSendOutcome,
    /// Identificador da mensagem no provider. Único **dentro da conexão**: é a
    /// idempotência do que chega, e o provider só garante unicidade no escopo
    /// dele.
    pub provider_message_id: String,
    /// Recibo de leitura do provider (RFC3339). Mesma ressalva.
    pub read_at: Option<DateTime<Utc>>,
    /// Motivo da recusa: `recipient_unavailable` | `invalid_recipient` |
    /// `suppressed` | `quota_exhausted` | `window_closed` |
    /// `template_not_approved` | `unsupported_capability` |
    /// `connection_not_ready` | `connection_blocked` | `media_unavailable`.
    /// Vazio quando não houve recusa.
    pub rejection: String,
    /// O trecho da respondida, para o quadro da citação. Vem na leitura do fio
    /// e na resposta do envio; `null` sem citada.
    pub reply_to: Option<SocialMessageQuoteDto>,
    /// A mensagem deste fio que esta responde. `null` = não
    /// responde a nenhuma, ou responde a uma que o fio não tem.
    pub reply_to_message_id: Option<String>,
    /// Quando quem atende apagou a mensagem para todos (RFC3339).
    /// `null` = não apagada. A mensagem fica no fio, e a tela mostra
    /// "apagada".
    pub revoked_at: Option<String>,
    /// Quem apagou. `null` sem apagar.
    pub revoked_by_member_id: Option<String>,
    /// Membro que enviou. Vazio em recebida e em envio automatizado.
    pub sent_by_member_id: String,
}

/// Página do fio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MessagesPageDto {
    /// Mensagens, da mais nova para a mais antiga.
    pub items: Vec<MessageDto>,
    /// Cursor **opaco** da próxima página; vazio quando acabou. O cliente
    /// devolve o que recebeu e nunca o monta.
    pub next_page_token: String,
}

impl crate::Page for MessagesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MessagesPageDto {
    type Item = MessageDto;
    fn into_items(self) -> Vec<MessageDto> {
        self.items
    }
}

/// Um "Entrar com Facebook" em curso ou terminado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MetaLoginDto {
    /// Só na abertura: para onde o navegador vai. Nunca devolvida depois.
    pub authorize_url: Option<String>,
    /// As Páginas que servem, quando `authorized`.
    pub candidates: Vec<MetaPageCandidateDto>,
    /// A conexão que ele vincula.
    pub connection_id: String,
    /// Até quando vale (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// `canceled`, `missing_permissions`, `no_pages`, `provider_refused` ou
    /// `expired`, quando não deu certo.
    pub failure: Option<SocialMetaLoginFailure>,
    /// Id do login.
    pub id: String,
    /// Permissões obrigatórias que a pessoa não concedeu.
    pub missing_permissions: Vec<String>,
    /// `pending`, `authorized`, `linked`, `failed` ou `expired`.
    pub status: SocialMetaLoginStatus,
}

/// Uma Página que o login enxerga e que serve para a conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MetaPageCandidateDto {
    /// Só no Instagram: a conta profissional ligada à Página.
    pub instagram_account_id: Option<String>,
    /// Só no Instagram: o `@` da conta.
    pub instagram_username: Option<String>,
    /// Id da Página.
    pub page_id: String,
    /// Nome da Página.
    pub page_name: String,
}

/// Corpo da moderação de um comentário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModerateCommentBody {
    /// `hide` | `unhide` | `delete` | `handle` | `unhandle`.
    pub action: SocialCommentAction,
}

impl ModerateCommentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(action: SocialCommentAction) -> Self {
        Self { action }
    }
}

/// Corpo do silenciar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MuteConversationBody {
    /// Até quando (RFC3339, no futuro). Ausente = para sempre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub until: Nullable<DateTime<Utc>>,
}

impl MuteConversationBody {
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

/// Uma nota interna.
///
/// ⚠️ **Nunca sai para o contato.** Recurso separado da mensagem justamente por
/// isso: uma flag `internal` na mesma coleção é um filtro que alguém esquece, e
/// o que vaza é o que o atendente escreveu sobre o cliente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NoteDto {
    /// Quem escreveu. Nota sem autor não serve para nada: o valor dela é saber
    /// quem viu o quê.
    pub author_member_id: String,
    /// Texto da nota. Vazio quando apagada.
    pub body: String,
    /// Conversa anotada.
    pub conversation_id: String,
    /// Quando foi escrita (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Apagada pelo autor: fica no fio, sem texto.
    pub deleted: bool,
    /// Última edição (RFC3339); `null` = nunca editada.
    pub edited_at: Option<DateTime<Utc>>,
    /// Id da nota.
    pub id: String,
    /// Vínculos (membros) mencionados, na ordem do texto.
    pub mention_member_ids: Vec<String>,
}

/// Página de notas internas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NotesPageDto {
    /// Notas, da mais nova para a mais antiga.
    pub items: Vec<NoteDto>,
    /// Cursor **opaco** da próxima página; vazio quando acabou.
    pub next_page_token: String,
}

impl crate::Page for NotesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for NotesPageDto {
    type Item = NoteDto;
    fn into_items(self) -> Vec<NoteDto> {
        self.items
    }
}

/// Corpo da abertura de conversa (primeiro toque).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OpenConversationBody {
    /// Por qual conexão a conversa vai sair.
    pub connection_id: String,
    /// O número, em qualquer formatação: o serviço normaliza para E.164.
    pub to: String,
}

impl OpenConversationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(connection_id: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            connection_id: connection_id.into(),
            to: to.into(),
        }
    }
}

/// Abertura de chamado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OpenTicketBody {
    /// Atendente (membro). Ausente com conversa = o atendente da conversa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub assigned_member_id: Nullable<String>,
    /// Arquivos do Files deste tenant (ids), até 10, sem repetição. Entram
    /// na idempotência: a mesma chave com outros anexos é `409`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub attachment_file_ids: Nullable<Vec<String>>,
    /// Categoria (Snowflake). Dá o prazo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Conversa do Inbox de onde o chamado nasce.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub conversation_id: Nullable<String>,
    /// Descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Chave de idempotência do cliente. A mesma chave com o mesmo corpo
    /// devolve o chamado já aberto; com outro corpo, `409`.
    pub idempotency_key: String,
    /// `low`, `normal` (padrão), `high` ou `urgent`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub priority: Nullable<String>,
    /// Telefone ou e-mail de quem pediu. Ausente com conversa = o do contato.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub requester_contact: Nullable<String>,
    /// Quem pediu. Ausente com conversa = o nome do contato.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub requester_name: Nullable<String>,
    /// Assunto.
    pub subject: String,
}

impl OpenTicketBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>, subject: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            subject: subject.into(),
            assigned_member_id: Nullable::Absent,
            attachment_file_ids: Nullable::Absent,
            category_id: Nullable::Absent,
            conversation_id: Nullable::Absent,
            description: Nullable::Absent,
            priority: Nullable::Absent,
            requester_contact: Nullable::Absent,
            requester_name: Nullable::Absent,
        }
    }

    /// Preenche `assigned_member_id`.
    #[must_use]
    #[inline]
    pub fn assigned_member_id(mut self, assigned_member_id: impl Into<Nullable<String>>) -> Self {
        self.assigned_member_id = assigned_member_id.into();
        self
    }

    /// Preenche `attachment_file_ids`.
    #[must_use]
    #[inline]
    pub fn attachment_file_ids(
        mut self,
        attachment_file_ids: impl Into<Nullable<Vec<String>>>,
    ) -> Self {
        self.attachment_file_ids = attachment_file_ids.into();
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `conversation_id`.
    #[must_use]
    #[inline]
    pub fn conversation_id(mut self, conversation_id: impl Into<Nullable<String>>) -> Self {
        self.conversation_id = conversation_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `priority`.
    #[must_use]
    #[inline]
    pub fn priority(mut self, priority: impl Into<Nullable<String>>) -> Self {
        self.priority = priority.into();
        self
    }

    /// Preenche `requester_contact`.
    #[must_use]
    #[inline]
    pub fn requester_contact(mut self, requester_contact: impl Into<Nullable<String>>) -> Self {
        self.requester_contact = requester_contact.into();
        self
    }

    /// Preenche `requester_name`.
    #[must_use]
    #[inline]
    pub fn requester_name(mut self, requester_name: impl Into<Nullable<String>>) -> Self {
        self.requester_name = requester_name.into();
        self
    }
}

/// O descadastro automático da organização.
///
/// ⚠️ Bloquear aqui é bloquear **na plataforma** (a lista de bloqueio do
/// tenant), nunca o contato no WhatsApp.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptOutSettingsDto {
    /// `false` enquanto a organização nunca salvou: o que está aqui é o padrão.
    pub customized: bool,
    /// Desligado, só as palavras fixas (a mensagem inteira `sair`, `parar`...)
    /// bloqueiam.
    pub enabled: bool,
    /// Mensagem enviada ao contato antes do bloqueio. Vazia bloqueia direto.
    pub farewell: String,
    /// Frases que, numa das primeiras respostas a uma campanha, bloqueiam o
    /// contato. Sem acento, caixa ou pontuação na comparação; palavra inteira.
    pub phrases: Vec<String>,
    /// Quantas respostas depois do envio de campanha são lidas.
    pub reply_window: i32,
    /// Última gravação (RFC3339). `null` no padrão.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Corpo da pausa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PauseConnectionBody {
    /// Por que está sendo pausada. Vai para o histórico da conexão, que é o
    /// documento que alguém lê meses depois para entender por que o número
    /// parou.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl PauseConnectionBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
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

/// O andamento de um pedido, para a pessoa que pediu.
///
/// ⚠️ **Não** carrega o `meta_user_id` nem a contagem de conexões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PrivacyRequestStatusDto {
    /// Quando foi concluído.
    pub completed_at: Option<DateTime<Utc>>,
    /// O código consultado.
    pub confirmation_code: String,
    /// `deauthorize` ou `data_deletion`.
    pub kind: SocialPrivacyRequestKind,
    /// Quando o pedido chegou.
    pub received_at: DateTime<Utc>,
    /// O que foi feito, quando o operador escreveu.
    pub resolution_note: Option<String>,
    /// `received`, `needs_operator`, `nothing_to_erase` ou `completed`.
    pub status: SocialPrivacyRequestStatus,
}

/// As respostas prontas do escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuickRepliesDto {
    /// As respostas.
    pub items: Vec<QuickReplyDto>,
}

/// Resposta pronta chamada pelo atalho no compositor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuickReplyDto {
    /// O texto que vai para o compositor.
    pub body: String,
    /// Quando nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id da resposta.
    pub id: String,
    /// Organização dona. Vazio = do tenant inteiro.
    pub organization_id: String,
    /// Atalho, sem a barra: `boas-vindas`.
    pub shortcut: String,
    /// Última alteração (RFC3339).
    pub updated_at: DateTime<Utc>,
}

/// Satisfação do cliente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RatingBody {
    /// Comentário do cliente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub comment: Nullable<String>,
    /// Nota de 1 a 5.
    pub score: i32,
}

impl RatingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(score: i32) -> Self {
        Self {
            score,
            comment: Nullable::Absent,
        }
    }

    /// Preenche `comment`.
    #[must_use]
    #[inline]
    pub fn comment(mut self, comment: impl Into<Nullable<String>>) -> Self {
        self.comment = comment.into();
        self
    }
}

/// Corpo da reação a uma mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReactionBody {
    /// Um emoji só (até 32 bytes: a família com tom de pele cabe). Texto, dois
    /// emojis ou espaço são recusados pelo serviço.
    pub emoji: String,
}

impl ReactionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(emoji: impl Into<String>) -> Self {
        Self {
            emoji: emoji.into(),
        }
    }
}

/// Corpo do nome novo da conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RenameConnectionBody {
    /// O nome, de 1 a 120 caracteres depois de aparar os espaços. A regra é
    /// do `social_media`; aqui só o teto de transporte.
    pub label: String,
}

impl RenameConnectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

/// Corpo da resposta a um comentário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReplyToCommentBody {
    /// O texto (1-2200 caracteres).
    pub body: String,
    /// Chave de idempotência da resposta (1-128 caracteres ASCII visíveis). Repetir com a mesma chave devolve o comentário já
    /// respondido, sem publicar de novo; o cabeçalho `Idempotency-Key` vale o
    /// mesmo, e os dois juntos têm de ser iguais. Sem chave nenhuma, cada pedido
    /// é uma resposta nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Mensagem direta a quem comentou, em vez de resposta no post.
    ///
    /// ⚠️ É o único caminho para falar com quem comentou, e a Meta aceita
    /// **uma** por comentário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub private: Nullable<bool>,
}

impl ReplyToCommentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            idempotency_key: Nullable::Absent,
            private: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `private`.
    #[must_use]
    #[inline]
    pub fn private(mut self, private: impl Into<Nullable<bool>>) -> Self {
        self.private = private.into();
        self
    }
}

/// Corpo de colar a sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveInstagramSessionBody {
    /// A pessoa aceita que o Instagram (Meta) pode pedir verificação,
    /// bloquear ou restringir a conta. Sem `true`, 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accept_meta_risk: Option<bool>,
    /// A conta cuja sessão é trocada. Ausente = conta nova (ou a conta em
    /// que a mesma conta do Instagram já estava).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub account_id: Nullable<String>,
    /// O valor do cookie `sessionid` (ou o cabeçalho de cookie inteiro).
    pub session_id: String,
}

impl SaveInstagramSessionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            accept_meta_risk: None,
            account_id: Nullable::Absent,
        }
    }

    /// Preenche `accept_meta_risk`.
    #[must_use]
    #[inline]
    pub fn accept_meta_risk(mut self, accept_meta_risk: bool) -> Self {
        self.accept_meta_risk = Some(accept_meta_risk);
        self
    }

    /// Preenche `account_id`.
    #[must_use]
    #[inline]
    pub fn account_id(mut self, account_id: impl Into<Nullable<String>>) -> Self {
        self.account_id = account_id.into();
        self
    }
}

/// Corpo da configuração do descadastro automático. Substitui a inteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveOptOutSettingsBody {
    /// Liga ou desliga as frases.
    pub enabled: bool,
    /// Despedida antes do bloqueio (até 1000 caracteres). Ausente ou vazia
    /// bloqueia direto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub farewell: Nullable<String>,
    /// Até 200 frases de até 120 caracteres.
    pub phrases: Vec<String>,
}

impl SaveOptOutSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(enabled: bool, phrases: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            enabled,
            phrases: phrases.into_iter().map(Into::into).collect(),
            farewell: Nullable::Absent,
        }
    }

    /// Preenche `farewell`.
    #[must_use]
    #[inline]
    pub fn farewell(mut self, farewell: impl Into<Nullable<String>>) -> Self {
        self.farewell = farewell.into();
        self
    }
}

/// Corpo da resposta pronta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveQuickReplyBody {
    /// O texto que vai para o compositor (1-4096 caracteres).
    pub body: String,
    /// Atalho, sem a barra: `boas-vindas`.
    pub shortcut: String,
}

impl SaveQuickReplyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>, shortcut: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            shortcut: shortcut.into(),
        }
    }
}

/// Corpo da escolha da Página.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SelectMetaLoginPageBody {
    /// Uma das Páginas oferecidas em `candidates`.
    pub page_id: String,
}

impl SelectMetaLoginPageBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(page_id: impl Into<String>) -> Self {
        Self {
            page_id: page_id.into(),
        }
    }
}

/// As ações a repassar ao navegador, na ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendInstagramLoginInputBody {
    /// 1 a 50 ações.
    pub inputs: Vec<InstagramLoginInputDto>,
}

impl SendInstagramLoginInputBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(inputs: impl IntoIterator<Item = impl Into<InstagramLoginInputDto>>) -> Self {
        Self {
            inputs: inputs.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo do envio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SendMessageBody {
    /// Anexo **já** no `archive`. Esta rota não recebe bytes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub archive_file_id: Nullable<String>,
    /// Texto. Pode ser vazio quando o envio é só anexo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub body: Nullable<String>,
    /// Marca este envio como **abordagem fria**, consumindo a segunda cota.
    ///
    /// Quem envia é quem sabe: o módulo não distingue sozinho um retorno de
    /// atendimento de um primeiro toque. Declarar `false` numa conversa que
    /// nunca recebeu nada não engana ninguém - o serviço soma as duas
    /// informações e o primeiro toque continua sendo frio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cold: Nullable<bool>,
    /// Chave de idempotência do chamador, por conversa.
    ///
    /// ⚠️ Numa tela de atendimento o clique duplo é o caso comum, não a exceção.
    /// Duas chamadas com a mesma chave produzem **uma** mensagem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// "Responder": a mensagem **desta** conversa que o envio
    /// cita. Tem de ter passado pelo provider; outra conversa ou mensagem sem
    /// id no provider dá 422. Ignorado com template.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_to_message_id: Nullable<String>,
    /// Template aprovado, no lugar do texto livre.
    ///
    /// É o único jeito de a mensagem sair com a janela de 24h fechada. Com ele,
    /// `body` e `archive_file_id` vêm vazios.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub template_id: Nullable<String>,
    /// Os valores de `{{1}}`..`{{n}}` do template, na ordem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_params: Option<Vec<String>>,
    /// O anexo de áudio sai como **mensagem de voz** (a gravação), e não como
    /// arquivo de som. Exige `archive_file_id`; só vale para Ogg/Opus
    /// no WhatsApp não oficial, e nos outros casos o áudio sai como arquivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_note: Option<bool>,
}

impl SendMessageBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            archive_file_id: Nullable::Absent,
            body: Nullable::Absent,
            cold: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            reply_to_message_id: Nullable::Absent,
            template_id: Nullable::Absent,
            template_params: None,
            voice_note: None,
        }
    }

    /// Preenche `archive_file_id`.
    #[must_use]
    #[inline]
    pub fn archive_file_id(mut self, archive_file_id: impl Into<Nullable<String>>) -> Self {
        self.archive_file_id = archive_file_id.into();
        self
    }

    /// Preenche `body`.
    #[must_use]
    #[inline]
    pub fn body(mut self, body: impl Into<Nullable<String>>) -> Self {
        self.body = body.into();
        self
    }

    /// Preenche `cold`.
    #[must_use]
    #[inline]
    pub fn cold(mut self, cold: impl Into<Nullable<bool>>) -> Self {
        self.cold = cold.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `reply_to_message_id`.
    #[must_use]
    #[inline]
    pub fn reply_to_message_id(mut self, reply_to_message_id: impl Into<Nullable<String>>) -> Self {
        self.reply_to_message_id = reply_to_message_id.into();
        self
    }

    /// Preenche `template_id`.
    #[must_use]
    #[inline]
    pub fn template_id(mut self, template_id: impl Into<Nullable<String>>) -> Self {
        self.template_id = template_id.into();
        self
    }

    /// Preenche `template_params`.
    #[must_use]
    #[inline]
    pub fn template_params(
        mut self,
        template_params: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.template_params = Some(template_params.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `voice_note`.
    #[must_use]
    #[inline]
    pub fn voice_note(mut self, voice_note: bool) -> Self {
        self.voice_note = Some(voice_note);
        self
    }
}

/// O que aconteceu com um envio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendMessageResultDto {
    /// A mensagem gravada. Existe **mesmo em recusa**: a tentativa fica no fio,
    /// e sumir com ela faria o atendente reescrever o que já foi recusado.
    pub message: Option<MessageDto>,
    /// `pending` | `accepted` | `rejected` | `unknown`.
    pub outcome: SocialSendOutcome,
    /// Motivo classificado da recusa. Vazio quando não houve.
    pub rejection: String,
    /// Motivo em texto de gente. ⚠️ Escrito pela plataforma, **nunca** copiado
    /// da resposta do provider.
    pub rejection_detail: String,
}

/// Corpo dos tetos do cliente.
///
/// ⚠️ É **substituição inteira**, não remendo: campo ausente remove aquele
/// teto. Por isso é `PUT`. O limite (topo da escala) é regra do serviço, não
/// desta camada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SetConnectionCapsBody {
    /// A escala sobe sozinha até o teto, um degrau por dia trabalhado.
    /// Ausente = ligada. Desligar é aceitar o risco de o provider restringir o
    /// número cedo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub auto_warmup: Nullable<bool>,
    /// Teto de abordagem fria, no mesmo sentido. Zero mantém o atendimento e
    /// para a prospecção.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cold_cap_override: Nullable<i32>,
    /// Teto total do dia. Com a escala ligada é o máximo até onde ela sobe;
    /// desligada, vale desde o primeiro dia. Ausente = sem máximo (ligada) ou
    /// o degrau (desligada).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub daily_cap_override: Nullable<i32>,
}

impl SetConnectionCapsBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            auto_warmup: Nullable::Absent,
            cold_cap_override: Nullable::Absent,
            daily_cap_override: Nullable::Absent,
        }
    }

    /// Preenche `auto_warmup`.
    #[must_use]
    #[inline]
    pub fn auto_warmup(mut self, auto_warmup: impl Into<Nullable<bool>>) -> Self {
        self.auto_warmup = auto_warmup.into();
        self
    }

    /// Preenche `cold_cap_override`.
    #[must_use]
    #[inline]
    pub fn cold_cap_override(mut self, cold_cap_override: impl Into<Nullable<i32>>) -> Self {
        self.cold_cap_override = cold_cap_override.into();
        self
    }

    /// Preenche `daily_cap_override`.
    #[must_use]
    #[inline]
    pub fn daily_cap_override(mut self, daily_cap_override: impl Into<Nullable<i32>>) -> Self {
        self.daily_cap_override = daily_cap_override.into();
        self
    }
}

/// Corpo do modo de atendimento da conexão.
///
/// ⚠️ É **substituição inteira**, como o dos tetos: campo opcional ausente
/// remove a configuração. Faixas e a regra "encerramento só em `attendance`"
/// são do serviço, não desta camada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetConnectionServiceBody {
    /// Meta de primeira resposta em minutos (1-1440). Ausente = padrão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub first_response_target_minutes: Nullable<i32>,
    /// Minutos sem mensagem para resolver a conversa sozinha (5-43200).
    /// Ausente = nunca. Recusado fora de `attendance`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idle_close_minutes: Nullable<i32>,
    /// `simple` ou `attendance`.
    pub service_mode: SocialServiceMode,
}

impl SetConnectionServiceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(service_mode: SocialServiceMode) -> Self {
        Self {
            service_mode,
            first_response_target_minutes: Nullable::Absent,
            idle_close_minutes: Nullable::Absent,
        }
    }

    /// Preenche `first_response_target_minutes`.
    #[must_use]
    #[inline]
    pub fn first_response_target_minutes(
        mut self,
        first_response_target_minutes: impl Into<Nullable<i32>>,
    ) -> Self {
        self.first_response_target_minutes = first_response_target_minutes.into();
        self
    }

    /// Preenche `idle_close_minutes`.
    #[must_use]
    #[inline]
    pub fn idle_close_minutes(mut self, idle_close_minutes: impl Into<Nullable<i32>>) -> Self {
        self.idle_close_minutes = idle_close_minutes.into();
        self
    }
}

/// Corpo da troca dos usos da conexão.
///
/// ⚠️ É **substituição inteira**: a lista mandada vira a lista da conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetConnectionUsagesBody {
    /// Ao menos um, e só os que o provider oferece (`offered_usages`).
    pub usages: Vec<SocialConnectionUsage>,
}

impl SetConnectionUsagesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(usages: impl IntoIterator<Item = impl Into<SocialConnectionUsage>>) -> Self {
        Self {
            usages: usages.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo da troca de etiquetas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetConversationLabelsBody {
    /// O conjunto INTEIRO de etiquetas da conversa. Lista vazia tira todas.
    ///
    /// ⚠️ Substitui, não acrescenta: com dois atendentes na mesma conversa, um
    /// par adicionar/remover converge para um conjunto que nenhum dos dois
    /// pediu, e ninguém consegue dizer quem mudou o quê.
    pub label_ids: Vec<String>,
}

impl SetConversationLabelsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            label_ids: label_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo do encerramento ou da reabertura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetConversationStatusBody {
    /// `open` ou `resolved`.
    pub status: SocialConversationStatus,
}

impl SetConversationStatusBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: SocialConversationStatus) -> Self {
        Self { status }
    }
}

/// Corpo de acrescentar uma peça.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialAddLiveItemBody {
    /// Código curto que a pessoa comenta (`A12`). Sem diferença de caixa.
    pub code: String,
    /// Link próprio da peça. Ausente = montado a partir da base da loja.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub link: Nullable<String>,
    /// A variação do catálogo. Nome e preço vêm de lá.
    pub variant_id: String,
}

impl SocialAddLiveItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, variant_id: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            variant_id: variant_id.into(),
            link: Nullable::Absent,
        }
    }

    /// Preenche `link`.
    #[must_use]
    #[inline]
    pub fn link(mut self, link: impl Into<Nullable<String>>) -> Self {
        self.link = link.into();
        self
    }
}

/// Corpo de assumir contatos sem responsável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialAdoptOrphanedContactsBody {
    /// Quem recebe. Tem de estar ativo na organização da sessão.
    pub member_id: String,
    /// Só os contatos que eram deste membro. Ausente = todos os que estão sem
    /// responsável na organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub orphaned_from_member_id: Nullable<String>,
}

impl SocialAdoptOrphanedContactsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>) -> Self {
        Self {
            member_id: member_id.into(),
            orphaned_from_member_id: Nullable::Absent,
        }
    }

    /// Preenche `orphaned_from_member_id`.
    #[must_use]
    #[inline]
    pub fn orphaned_from_member_id(
        mut self,
        orphaned_from_member_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.orphaned_from_member_id = orphaned_from_member_id.into();
        self
    }
}

string_enum! {
    /// O que fazer com o responsável ausente.
    pub enum SocialAssignmentFallbackKind {
        Queue = "queue",
        WaitThenQueue = "wait_then_queue",
    }
}

string_enum! {
    /// Quem recebe a conversa que volta.
    pub enum SocialAssignmentModeKind {
        PerSession = "per_session",
        Window = "window",
        Portfolio = "portfolio",
    }
}

/// As regras de atendimento da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialAssignmentPoliciesDto {
    /// As regras gravadas. Vazio = nenhuma, e a atribuição segue manual.
    pub items: Vec<SocialAssignmentPolicyDto>,
}

/// O resultado de apagar uma regra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialAssignmentPolicyDeletedDto {
    /// `false` = não havia regra gravada ali.
    pub deleted: bool,
}

/// Uma regra de atendimento gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialAssignmentPolicyDto {
    /// Quando nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Como a fila é distribuída. Só leitura.
    pub distribution: SocialQueueDistributionKind,
    /// `queue` ou `wait_then_queue`.
    pub fallback: SocialAssignmentFallbackKind,
    /// Minutos de espera. `null` com `queue`.
    pub fallback_wait_minutes: Option<i32>,
    /// Id.
    pub id: String,
    /// `per_session`, `window` ou `portfolio`.
    pub mode: SocialAssignmentModeKind,
    /// A organização dona da regra.
    pub organization_id: Option<String>,
    /// O canal ou a unidade. `null` na regra da organização.
    pub scope_id: Option<String>,
    /// `organization`, `connection` ou `unit`.
    pub scope_kind: SocialAssignmentScopeKind,
    /// Quando mudou (RFC3339).
    pub updated_at: DateTime<Utc>,
    /// Quem gravou por último. `null` = sem membro.
    pub updated_by_member_id: Option<String>,
    /// A janela vai até o fim do dia.
    pub window_end_of_day: bool,
    /// Horas da janela. `null` fora do modo `window` ou com janela até o fim
    /// do dia.
    pub window_hours: Option<i32>,
}

string_enum! {
    /// A quem a regra de atendimento vale.
    pub enum SocialAssignmentScopeKind {
        Organization = "organization",
        Connection = "connection",
        Unit = "unit",
    }
}

string_enum! {
    /// Regra da legenda de um formato: só documenta os valores, o
    /// fio é texto.
    pub enum SocialCaptionRule {
        Forbidden = "forbidden",
        Optional = "optional",
        Required = "required",
    }
}

string_enum! {
    /// Ação de moderação sobre um comentário: só documenta os valores, o fio é texto.
    pub enum SocialCommentAction {
        Hide = "hide",
        Unhide = "unhide",
        Delete = "delete",
        Handle = "handle",
        Unhandle = "unhandle",
    }
}

string_enum! {
    /// Estado de uma conexão, do desafio de vínculo e das transições: só documenta os valores, o fio é texto.
    pub enum SocialConnectionStatus {
        Pending = "pending",
        Linking = "linking",
        Connected = "connected",
        Paused = "paused",
        Tripped = "tripped",
        Disconnected = "disconnected",
        ReauthRequired = "reauth_required",
    }
}

string_enum! {
    /// Uso de uma conexão: só documenta os valores, o fio é texto.
    pub enum SocialConnectionUsage {
        Capture = "capture",
        Campaign = "campaign",
        AiAttendance = "ai_attendance",
        Chatbot = "chatbot",
        Inbox = "inbox",
    }
}

string_enum! {
    /// Tipo de contato: só documenta os valores, o fio é texto.
    pub enum SocialContactKind {
        Person = "person",
        Group = "group",
    }
}

/// Uma troca de responsável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialContactOwnerChangeDto {
    /// Quem fez a troca. `null` = o sistema.
    pub actor_member_id: Option<String>,
    /// Quando (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Quem respondia. `null` = ninguém.
    pub from_member_id: Option<String>,
    /// `manual`, `successor`, `member_left` ou `orphan_adopted`.
    pub reason: SocialContactOwnerChangeReason,
    /// Quem passou a responder. `null` = ninguém.
    pub to_member_id: Option<String>,
}

string_enum! {
    /// Por que o responsável mudou.
    pub enum SocialContactOwnerChangeReason {
        Manual = "manual",
        Successor = "successor",
        MemberLeft = "member_left",
        OrphanAdopted = "orphan_adopted",
    }
}

/// O responsável pelo contato de uma conversa, com as trocas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialContactOwnerDetailDto {
    /// As trocas, da mais nova.
    pub history: Vec<SocialContactOwnerChangeDto>,
    /// O responsável de agora.
    pub owner: SocialContactOwnerDto,
}

/// O responsável por um contato, na lista da carteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialContactOwnerDto {
    /// O nome que o contato usa no canal. Vem só na lista da carteira e para
    /// quem pode ler conversas (`social.conversation.read`). `null` = o canal
    /// não informou, ou fora desses casos.
    pub contact_display_name: Option<String>,
    /// O contato.
    pub contact_id: String,
    /// O endereço do contato no canal: telefone só com dígitos no WhatsApp, id
    /// da conta no Instagram. Mesmas condições de `contact_display_name`.
    pub contact_identifier: Option<String>,
    /// A conversa mais recente do contato nesta organização, para abrir a
    /// partir da lista. Mesmas condições de `contact_display_name`; `null`
    /// também quando não há conversa.
    pub latest_conversation_id: Option<String>,
    /// A organização da carteira.
    pub organization_id: Option<String>,
    /// De quem era o contato que ficou sem responsável. `null` = de ninguém.
    pub orphaned_from_member_id: Option<String>,
    /// O responsável. `null` = sem responsável.
    pub owner_member_id: Option<String>,
    /// Quando mudou (RFC3339). `null` = nunca teve responsável.
    pub updated_at: Option<DateTime<Utc>>,
    /// Quem mudou por último. `null` = sem membro.
    pub updated_by_member_id: Option<String>,
}

/// Página da carteira de contatos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialContactOwnersPageDto {
    /// Os contatos com registro na carteira.
    pub items: Vec<SocialContactOwnerDto>,
    /// Cursor da página seguinte. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for SocialContactOwnersPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SocialContactOwnersPageDto {
    type Item = SocialContactOwnerDto;
    fn into_items(self) -> Vec<SocialContactOwnerDto> {
        self.items
    }
}

/// O resultado de mover contatos em massa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialContactPortfolioMoveDto {
    /// `false` = sobrou contato; repita o mesmo pedido para continuar.
    pub complete: bool,
    /// Quantos contatos mudaram nesta chamada.
    pub moved: i32,
}

string_enum! {
    /// Caixa do inbox: só documenta os valores, o fio é texto.
    pub enum SocialConversationBox {
        Inbox = "inbox",
        Archived = "archived",
    }
}

string_enum! {
    /// Estado de trabalho de uma conversa: só documenta os valores, o fio é texto.
    pub enum SocialConversationStatus {
        Open = "open",
        Resolved = "resolved",
    }
}

/// Corpo da criação de post.
///
/// A forma que o provider aceita (arquivos por formato, imagem ou vídeo,
/// legenda) é conferida no serviço, não aqui; a tela a lê de
/// `GET /v1/social/connections/{id}/post-formats`. Os tetos daqui só limitam o
/// tamanho do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialCreatePostBody {
    /// Os arquivos no `archive`, na ordem do carrossel. Imagem JPEG, PNG
    /// ou WebP (convertida para JPEG no serviço) e vídeo MP4 ou MOV, conforme
    /// o formato. Vazio em `text`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_file_ids: Option<Vec<String>>,
    /// Legenda. Ausente em Story; obrigatória em `text`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub caption: Nullable<String>,
    /// As conexões (Instagram ou Página do Facebook) por onde o post sai, de 1
    /// a 20, sem repetir. Cada uma vira um destino com fila e
    /// estado próprios; se alguma não publica o formato, o post inteiro é
    /// recusado.
    pub connection_ids: Vec<String>,
    /// Chave de idempotência da criação (1 a 128 caracteres ASCII visíveis). Repetir com a mesma chave e o mesmo pedido devolve o post
    /// já criado, sem criar outro; a mesma chave com outro pedido é 409. O
    /// cabeçalho `Idempotency-Key` vale o mesmo, e os dois juntos têm de ser
    /// iguais. Sem chave nenhuma, cada pedido é um post novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// `image`, `carousel`, `story`, `reel` ou `text`.
    pub kind: SocialPostKind,
    /// A hora, RFC3339. Ausente = rascunho.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scheduled_at: Nullable<DateTime<Utc>>,
}

impl SocialCreatePostBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        connection_ids: impl IntoIterator<Item = impl Into<String>>,
        kind: SocialPostKind,
    ) -> Self {
        Self {
            connection_ids: connection_ids.into_iter().map(Into::into).collect(),
            kind,
            archive_file_ids: None,
            caption: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            scheduled_at: Nullable::Absent,
        }
    }

    /// Preenche `archive_file_ids`.
    #[must_use]
    #[inline]
    pub fn archive_file_ids(
        mut self,
        archive_file_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.archive_file_ids = Some(archive_file_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `caption`.
    #[must_use]
    #[inline]
    pub fn caption(mut self, caption: impl Into<Nullable<String>>) -> Self {
        self.caption = caption.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `scheduled_at`.
    #[must_use]
    #[inline]
    pub fn scheduled_at(mut self, scheduled_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.scheduled_at = scheduled_at.into();
        self
    }
}

/// Corpo da criação do link público de vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SocialCreatePublicLinkBody {
    /// Rótulo de gente ("Aparelho da recepção").
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub label: Nullable<String>,
    /// Validade em horas (1-168). Ausente = 24.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_hours: Nullable<i32>,
}

impl SocialCreatePublicLinkBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            label: Nullable::Absent,
            valid_hours: Nullable::Absent,
        }
    }

    /// Preenche `label`.
    #[must_use]
    #[inline]
    pub fn label(mut self, label: impl Into<Nullable<String>>) -> Self {
        self.label = label.into();
        self
    }

    /// Preenche `valid_hours`.
    #[must_use]
    #[inline]
    pub fn valid_hours(mut self, valid_hours: impl Into<Nullable<i32>>) -> Self {
        self.valid_hours = valid_hours.into();
        self
    }
}

/// Corpo do cadastro de template.
///
/// A forma que a Meta aceita (nome, idioma, parâmetros sem buraco, um exemplo
/// por parâmetro) é conferida no serviço, não aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialCreateTemplateBody {
    /// Corpo com `{{1}}`..`{{n}}`.
    pub body: String,
    /// `marketing` ou `utility`.
    pub category: SocialTemplateCategory,
    /// Um exemplo por parâmetro, na ordem: a Meta analisa o template com eles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub examples: Option<Vec<String>>,
    /// Rodapé, opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub footer: Nullable<String>,
    /// Cabeçalho de texto, opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub header: Nullable<String>,
    /// Idioma, como `pt_BR`.
    pub language: String,
    /// Nome em `[a-z0-9_]`, único por conexão e idioma.
    pub name: String,
}

impl SocialCreateTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        body: impl Into<String>,
        category: SocialTemplateCategory,
        language: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            body: body.into(),
            category,
            language: language.into(),
            name: name.into(),
            examples: None,
            footer: Nullable::Absent,
            header: Nullable::Absent,
        }
    }

    /// Preenche `examples`.
    #[must_use]
    #[inline]
    pub fn examples(mut self, examples: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.examples = Some(examples.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `footer`.
    #[must_use]
    #[inline]
    pub fn footer(mut self, footer: impl Into<Nullable<String>>) -> Self {
        self.footer = footer.into();
        self
    }

    /// Preenche `header`.
    #[must_use]
    #[inline]
    pub fn header(mut self, header: impl Into<Nullable<String>>) -> Self {
        self.header = header.into();
        self
    }
}

/// Corpo do encaminhamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialForwardMessageBody {
    /// A conversa de destino, do mesmo escopo.
    pub conversation_id: String,
    /// Chave de idempotência, aqui ou no cabeçalho `Idempotency-Key`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
}

impl SocialForwardMessageBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(conversation_id: impl Into<String>) -> Self {
        Self {
            conversation_id: conversation_id.into(),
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

string_enum! {
    /// Por que o login do Instagram terminou sem sessão: só documenta os valores, o fio é texto.
    pub enum SocialInstagramLoginFailure {
        NoBrowser = "no_browser",
        BrowserLost = "browser_lost",
        BrowserError = "browser_error",
        Expired = "expired",
        Canceled = "canceled",
        Abandoned = "abandoned",
        LoginRequired = "login_required",
        Unavailable = "unavailable",
        AccountInUse = "account_in_use",
        AccountLimit = "account_limit",
    }
}

string_enum! {
    /// Tipo de uma ação sobre a tela do navegador: só documenta os valores, o fio é texto.
    pub enum SocialInstagramLoginInputKind {
        Click = "click",
        Text = "text",
        Key = "key",
        Scroll = "scroll",
        Credentials = "credentials",
        Code = "code",
    }
}

string_enum! {
    /// Estado do login do Instagram pelo navegador da casa: só documenta os valores, o fio é texto.
    pub enum SocialInstagramLoginStatus {
        Waiting = "waiting",
        Running = "running",
        Saving = "saving",
        Done = "done",
        Failed = "failed",
    }
}

string_enum! {
    /// Em que etapa a página de login do Instagram está: só documenta os valores, o fio é texto.
    pub enum SocialInstagramLoginStep {
        Credentials = "credentials",
        Checking = "checking",
        WrongCredentials = "wrong_credentials",
        Code = "code",
        WrongCode = "wrong_code",
        Manual = "manual",
    }
}

string_enum! {
    /// Último problema da sessão do Instagram: só documenta os valores, o fio é texto.
    pub enum SocialInstagramSessionProblem {
        LoginRequired = "login_required",
        CheckpointRequired = "checkpoint_required",
        RateLimited = "rate_limited",
    }
}

string_enum! {
    /// Estado da sessão do Instagram da captação: só documenta os valores, o fio é texto.
    pub enum SocialInstagramSessionStatus {
        Missing = "missing",
        Active = "active",
        Paused = "paused",
        ReauthRequired = "reauth_required",
    }
}

string_enum! {
    /// Tipo de uma interação com o conteúdo publicado: só documenta os valores, o fio é texto.
    pub enum SocialInteractionKind {
        Comment = "comment",
        PollReply = "poll_reply",
        DirectMessage = "direct_message",
        Mention = "mention",
    }
}

/// Uma peça da live.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialLiveItemDto {
    /// Código curto, normalizado em maiúsculas.
    pub code: String,
    /// Quando entrou (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Moeda (ISO 4217).
    pub currency: String,
    /// Id.
    pub id: String,
    /// Link enviado na mensagem privada.
    pub link: String,
    /// Nome tirado do catálogo.
    pub name: String,
    /// Ordem na lista.
    pub position: i32,
    /// Preço de venda, decimal em texto. `null` = sem preço.
    #[serde(default, with = "crate::wire::exact")]
    pub price: Option<Decimal>,
    /// Produto do catálogo.
    pub product_id: String,
    /// A sessão.
    pub session_id: String,
    /// Variação do catálogo.
    pub variant_id: String,
}

/// Um pedido que chegou por comentário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialLiveRequestDto {
    /// O código comentado.
    pub code: String,
    /// Quem comentou (id no Instagram).
    pub contact_identifier: String,
    /// Nome de quem comentou. Pode ser vazio.
    pub contact_name: String,
    /// Quando chegou (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// A interação (comentário) gravada.
    pub interaction_id: String,
    /// A peça. `null` quando a peça saiu da lista.
    pub item_id: Option<String>,
    /// `pending`, `sent`, `already_messaged`, `suppressed`,
    /// `quota_exhausted`, `already_replied`, `window_closed`,
    /// `connection_not_ready`, `unknown` ou `failed`.
    pub outcome: String,
    /// O id do comentário no Instagram.
    pub provider_comment_id: String,
}

/// Lista de pedidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialLiveRequestsDto {
    /// Os pedidos da sessão, do mais novo (até 500).
    pub items: Vec<SocialLiveRequestDto>,
}

/// A sessão com as peças ativas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialLiveSessionDetailDto {
    /// As peças, na ordem.
    pub items: Vec<SocialLiveItemDto>,
    /// A sessão.
    pub session: SocialLiveSessionDto,
}

/// Uma sessão de live. O token não volta aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialLiveSessionDto {
    /// A conexão do Instagram.
    pub connection_id: String,
    /// A peça em destaque. `null` = nenhuma.
    pub current_item_id: Option<String>,
    /// Texto da mensagem privada. Vazio = o padrão.
    pub dm_template: String,
    /// Quando terminou. `null` = ainda ativa.
    pub ended_at: Option<DateTime<Utc>>,
    /// Id.
    pub id: String,
    /// O último comentário recebido. `null` = nenhum.
    pub last_comment_at: Option<DateTime<Utc>>,
    /// `overlay` ou `showcase`.
    pub mode: String,
    /// Quando começou (RFC3339).
    pub started_at: DateTime<Utc>,
    /// Membro que abriu. Vazio sem membro.
    pub started_by_member_id: String,
    /// `active` ou `ended`.
    pub status: SocialLiveStatus,
    /// Base da loja. Pode ser vazia.
    pub store_base_url: String,
    /// Título.
    pub title: String,
    /// O último giro do token. `null` = nunca girado.
    pub token_rotated_at: Option<DateTime<Utc>>,
}

/// A sessão com o token da faixa, que só volta ao abrir e ao girar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialLiveSessionWithTokenDto {
    /// A sessão.
    pub session: SocialLiveSessionDto,
    /// O token da faixa (cabeçalho `X-Social-Live`). Só volta agora.
    pub token: Secret,
}

/// Lista de sessões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialLiveSessionsDto {
    /// As sessões da conexão, da mais nova (até 50).
    pub items: Vec<SocialLiveSessionDto>,
}

string_enum! {
    /// A situação da live, como sai no fio.
    pub enum SocialLiveStatus {
        Active = "active",
        Ended = "ended",
    }
}

string_enum! {
    /// Direção de uma mensagem: só documenta os valores, o fio é texto.
    pub enum SocialMessageDirection {
        Inbound = "inbound",
        Outbound = "outbound",
    }
}

/// O quadro de citação de uma resposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialMessageQuoteDto {
    /// Quem escreveu, em grupo. `null` quando não se sabe.
    pub author_display_name: Option<String>,
    /// O começo do texto (até 200 caracteres). Vazio quando era só anexo.
    pub body: String,
    /// `inbound` | `outbound`.
    pub direction: SocialMessageDirection,
    /// O tipo do anexo da citada, para o quadro dizer "foto", "áudio". `null`
    /// sem anexo.
    pub media_mime_type: Option<String>,
    /// Id da mensagem citada.
    pub message_id: String,
}

string_enum! {
    /// Por que um "Entrar com Facebook" não deu certo: só documenta os valores, o fio é texto.
    pub enum SocialMetaLoginFailure {
        Canceled = "canceled",
        MissingPermissions = "missing_permissions",
        NoPages = "no_pages",
        ProviderRefused = "provider_refused",
        Expired = "expired",
    }
}

string_enum! {
    /// Estado de um "Entrar com Facebook": só documenta os valores, o fio é texto.
    pub enum SocialMetaLoginStatus {
        Pending = "pending",
        Authorized = "authorized",
        Linked = "linked",
        Failed = "failed",
        Expired = "expired",
    }
}

string_enum! {
    /// Tipo da pessoa criada a partir do contato: só documenta os valores, o fio é texto.
    pub enum SocialPersonType {
        Individual = "individual",
        Legal = "legal",
    }
}

/// Um arquivo do post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPostAssetDto {
    /// A cópia gerenciada no cofre.
    pub archive_file_id: String,
    /// Tipo.
    pub mime_type: String,
    /// Ordem no carrossel, a partir de 0.
    pub position: i32,
}

/// Post agendado, com um destino por conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPostDto {
    /// Os arquivos, na ordem.
    pub assets: Vec<SocialPostAssetDto>,
    /// Legenda; vazia em Story.
    pub caption: String,
    /// Criação, RFC3339.
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// `image`, `carousel`, `story`, `reel` ou `text`.
    pub kind: SocialPostKind,
    /// A próxima hora entre os destinos na fila, RFC3339; `null` em rascunho.
    pub scheduled_at: Option<DateTime<Utc>>,
    /// O resumo dos destinos: `publishing` se algum sai agora, senão
    /// `scheduled` se algum espera, `draft`, `failed`, `published` e, por fim,
    /// `cancelled`.
    pub status: SocialPostStatus,
    /// Os destinos, um por conexão.
    pub targets: Vec<SocialPostTargetDto>,
    /// Última mudança, RFC3339.
    pub updated_at: DateTime<Utc>,
}

/// Um formato que a conexão publica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPostFormatDto {
    /// `forbidden`, `optional` ou `required`.
    pub caption: SocialCaptionRule,
    /// Aceita imagem (JPEG, PNG ou WebP).
    pub images: bool,
    /// `image`, `carousel`, `story`, `reel` ou `text`.
    pub kind: SocialPostKind,
    /// Maior quantidade de arquivos.
    pub max_assets: i32,
    /// Tamanho máximo da legenda, em caracteres.
    pub max_caption_len: i32,
    /// Os tipos de arquivo aceitos (`image/png`, `video/mp4`...); vazio no
    /// formato sem arquivo.
    pub mime_types: Vec<String>,
    /// Menor quantidade de arquivos.
    pub min_assets: i32,
    /// Aceita vídeo (MP4 ou MOV).
    pub videos: bool,
}

/// Os formatos de uma conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPostFormatsDto {
    /// Na ordem da tela; vazio quando a conexão não publica.
    pub items: Vec<SocialPostFormatDto>,
}

string_enum! {
    /// Formato de um post: só documenta os valores, o fio é texto.
    pub enum SocialPostKind {
        Image = "image",
        Carousel = "carousel",
        Story = "story",
        Reel = "reel",
        Text = "text",
    }
}

string_enum! {
    /// Estado de um post: só documenta os valores, o fio é texto.
    pub enum SocialPostStatus {
        Draft = "draft",
        Scheduled = "scheduled",
        Publishing = "publishing",
        Published = "published",
        Failed = "failed",
        Cancelled = "cancelled",
    }
}

/// Um destino do post: a conexão por onde ele sai, com fila e estado
/// próprios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPostTargetDto {
    /// Tentativas que falharam.
    pub attempts: i32,
    /// A conexão.
    pub connection_id: String,
    /// O motivo da última falha.
    pub failure_reason: String,
    /// Id do destino; é o `resource_id` do evento `social.post.published`.
    pub id: String,
    /// Quando a varredura tenta de novo, RFC3339; `null` fora da fila.
    pub next_attempt_at: Option<DateTime<Utc>>,
    /// Endereço público do post; vazio até sair.
    pub permalink: String,
    /// A mídia no provider; pode ficar vazia num post publicado cuja
    /// confirmação veio depois de uma queda.
    pub provider_media_id: String,
    /// Quando saiu, RFC3339; `null` até sair.
    pub published_at: Option<DateTime<Utc>>,
    /// A hora pedida, RFC3339; `null` em rascunho.
    pub scheduled_at: Option<DateTime<Utc>>,
    /// `draft`, `scheduled`, `publishing`, `published`, `failed` ou
    /// `cancelled`.
    pub status: SocialPostStatus,
    /// Última mudança, RFC3339.
    pub updated_at: DateTime<Utc>,
}

/// Página de posts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPostsPageDto {
    /// Posts, mais novos primeiro.
    pub items: Vec<SocialPostDto>,
    /// Token da próxima página; vazio no fim.
    pub next_page_token: String,
}

impl crate::Page for SocialPostsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SocialPostsPageDto {
    type Item = SocialPostDto;
    fn into_items(self) -> Vec<SocialPostDto> {
        self.items
    }
}

string_enum! {
    /// Tipo de um pedido de privacidade da Meta: só documenta os valores, o fio é texto.
    pub enum SocialPrivacyRequestKind {
        Deauthorize = "deauthorize",
        DataDeletion = "data_deletion",
    }
}

string_enum! {
    /// Estado de um pedido de privacidade da Meta: só documenta os valores, o fio é texto.
    pub enum SocialPrivacyRequestStatus {
        Received = "received",
        NeedsOperator = "needs_operator",
        NothingToErase = "nothing_to_erase",
        Completed = "completed",
    }
}

string_enum! {
    /// Provider de uma conexão, contato, interação ou bloqueio: só documenta os valores, o fio é texto.
    pub enum SocialProvider {
        WhatsappCloud = "whatsapp_cloud",
        WhatsappBaileys = "whatsapp_baileys",
        Instagram = "instagram",
        FacebookPage = "facebook_page",
        InstagramSession = "instagram_session",
        Telegram = "telegram",
    }
}

/// O que a página pública do link de vínculo vê: a situação da
/// conexão e o desafio, nada da conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPublicConnectionLinkDto {
    /// Quando o desafio morre (RFC3339). `null` sem desafio.
    pub challenge_expires_at: Option<DateTime<Utc>>,
    /// Quando o link deixa de abrir (RFC3339).
    pub link_expires_at: DateTime<Utc>,
    /// Código de pareamento. Vazio sem desafio ou quando ele é QR.
    pub pairing_code: String,
    /// Conteúdo do QR. Vazio sem desafio ou quando ele é código.
    pub qr_payload: String,
    /// Estado da conexão. `connected` = o aparelho foi vinculado.
    pub status: SocialConnectionStatus,
}

/// O link recém criado, com o token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPublicLinkCreatedDto {
    /// O link.
    pub link: SocialPublicLinkDto,
    /// O token, **uma vez só**: vai no endereço curto da página pública
    /// (`/vincular/<token>`). Perdeu, gere outro.
    pub token: Secret,
}

/// Um link público de vínculo. O token não volta aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPublicLinkDto {
    /// A conexão que o link vincula.
    pub connection_id: String,
    /// Quando nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Membro que criou. Vazio sem membro.
    pub created_by_member_id: String,
    /// Quando deixa de abrir (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// Rótulo de gente. Pode ser vazio.
    pub label: String,
    /// A última abertura pela página pública. `null` = nunca aberto.
    pub last_opened_at: Option<DateTime<Utc>>,
    /// Quando foi revogado. `null` = não revogado.
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Os links públicos de uma conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPublicLinksDto {
    /// Do mais novo para o mais antigo, com os revogados e os vencidos (até 50).
    pub items: Vec<SocialPublicLinkDto>,
}

/// O que a faixa pública mostra. Nunca leva dado de conta nem de cliente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPublicLiveDto {
    /// A peça em destaque. `null` = nenhuma.
    pub current: Option<SocialPublicLiveItemDto>,
    /// `overlay` ou `showcase`.
    pub mode: String,
    /// `active` ou `ended`.
    pub status: SocialLiveStatus,
    /// Título.
    pub title: String,
}

/// A peça em destaque na faixa pública.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialPublicLiveItemDto {
    /// Código curto.
    pub code: String,
    /// Moeda (ISO 4217).
    pub currency: String,
    /// Nome.
    pub name: String,
    /// Preço, decimal em texto. `null` = sem preço.
    #[serde(default, with = "crate::wire::exact")]
    pub price: Option<Decimal>,
}

string_enum! {
    /// Como a fila é distribuída.
    pub enum SocialQueueDistributionKind {
        Manual = "manual",
    }
}

/// Corpo da resposta em particular.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SocialReplyPrivateBody {
    /// O texto da resposta. Ausente ou vazio = só abre a conversa individual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub body: Nullable<String>,
    /// Chave de idempotência, obrigatória com texto (aqui ou no cabeçalho).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
}

impl SocialReplyPrivateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            body: Nullable::Absent,
            idempotency_key: Nullable::Absent,
        }
    }

    /// Preenche `body`.
    #[must_use]
    #[inline]
    pub fn body(mut self, body: impl Into<Nullable<String>>) -> Self {
        self.body = body.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }
}

/// O desfecho da resposta em particular.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialReplyPrivateDto {
    /// A conversa individual com o participante, na conexão do grupo.
    pub conversation: ConversationDto,
    /// O envio, quando veio texto. Recusa de negócio volta aqui, como no envio.
    pub send: Option<SendMessageResultDto>,
}

/// Corpo do agendamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialSchedulePostBody {
    /// Só o destino desta conexão. Ausente = todos os destinos
    /// que ainda podem mudar (rascunho, agendado ou falho).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub connection_id: Nullable<String>,
    /// A hora, RFC3339. No passado = publicar na próxima varredura.
    pub scheduled_at: DateTime<Utc>,
}

impl SocialSchedulePostBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(scheduled_at: DateTime<Utc>) -> Self {
        Self {
            scheduled_at,
            connection_id: Nullable::Absent,
        }
    }

    /// Preenche `connection_id`.
    #[must_use]
    #[inline]
    pub fn connection_id(mut self, connection_id: impl Into<Nullable<String>>) -> Self {
        self.connection_id = connection_id.into();
        self
    }
}

string_enum! {
    /// Desfecho de um envio: só documenta os valores, o fio é texto.
    pub enum SocialSendOutcome {
        Pending = "pending",
        Accepted = "accepted",
        Rejected = "rejected",
        Unknown = "unknown",
    }
}

/// Uma conexão por onde dá para falar com o número.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialSendRouteDto {
    /// A conexão pode enviar agora (conectada e fora de pausa).
    pub can_send: bool,
    /// A conexão.
    pub connection: ConnectionDto,
    /// A conversa que já existe nela com o número. Ausente = nenhuma.
    pub conversation: Option<ConversationDto>,
    /// É a conexão que a regra recomenda.
    pub recommended: bool,
    /// Só template sai por aqui agora: a janela do provider está fechada.
    pub requires_template: bool,
}

/// As rotas para um número.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialSendRoutesDto {
    /// A recomendada. Vazio = nenhuma (primeiro toque: a escolha é de quem
    /// atende).
    pub recommended_connection_id: String,
    /// Uma por conexão de WhatsApp do escopo que não foi desvinculada.
    pub routes: Vec<SocialSendRouteDto>,
}

string_enum! {
    /// Modo de atendimento de uma conexão: só documenta os valores, o fio é texto.
    pub enum SocialServiceMode {
        Simple = "simple",
        Attendance = "attendance",
    }
}

string_enum! {
    /// Por que o atendimento fechou.
    pub enum SocialServiceSessionCloseReason {
        Manual = "manual",
        Idle = "idle",
        WindowEnd = "window_end",
    }
}

/// Um atendimento, com o protocolo dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialServiceSessionDto {
    /// Quem atende, ou atendeu por último. `null` = ninguém.
    pub assignee_member_id: Option<String>,
    /// `manual`, `idle` ou `window_end`. `null` = ainda aberto.
    pub close_reason: Option<SocialServiceSessionCloseReason>,
    /// Quando fechou (RFC3339). `null` = ainda aberto.
    pub closed_at: Option<DateTime<Utc>>,
    /// O contato.
    pub contact_id: String,
    /// A conversa.
    pub conversation_id: String,
    /// Id.
    pub id: String,
    /// `customer_message` ou `continued`.
    pub open_reason: SocialServiceSessionOpenReason,
    /// Quando abriu (RFC3339).
    pub opened_at: DateTime<Utc>,
    /// A organização do atendimento.
    pub organization_id: Option<String>,
    /// O número que o cliente recebe.
    pub protocol: String,
    /// A pessoa para quem a regra encaminhou. `null` = nenhuma.
    pub routed_member_id: Option<String>,
    /// `legacy`, `queue`, `member`, `orphan` ou `hold`.
    pub routing: SocialServiceSessionRouting,
}

string_enum! {
    /// Por que o atendimento abriu.
    pub enum SocialServiceSessionOpenReason {
        CustomerMessage = "customer_message",
        Continued = "continued",
    }
}

string_enum! {
    /// Para onde o atendimento foi ao abrir.
    pub enum SocialServiceSessionRouting {
        Legacy = "legacy",
        Queue = "queue",
        Member = "member",
        Orphan = "orphan",
        Hold = "hold",
    }
}

/// Lista de atendimentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialServiceSessionsDto {
    /// Os atendimentos, do mais novo.
    pub items: Vec<SocialServiceSessionDto>,
}

/// Corpo de gravar uma regra de atendimento. Substitui a regra inteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialSetAssignmentPolicyBody {
    /// Com o responsável ausente: `queue` (fila na hora) ou `wait_then_queue`
    /// (espera antes da fila). Ausente = `queue`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fallback: Nullable<SocialAssignmentFallbackKind>,
    /// Minutos de espera, de 1 a 1440. Obrigatório com `wait_then_queue` e
    /// recusado com `queue`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fallback_wait_minutes: Nullable<i32>,
    /// `per_session` (cada atendimento na fila), `window` (o último atendente
    /// continua dentro da janela) ou `portfolio` (responsável fixo).
    pub mode: SocialAssignmentModeKind,
    /// `true` = a janela vai até o fim do dia, no lugar das horas. Só com
    /// `mode` `window`. Ausente = `false`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub window_end_of_day: Nullable<bool>,
    /// Horas da janela, de 1 a 720. Só com `mode` `window` e sem
    /// `window_end_of_day`. Ausente no modo `window` = 24.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub window_hours: Nullable<i32>,
}

impl SocialSetAssignmentPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mode: SocialAssignmentModeKind) -> Self {
        Self {
            mode,
            fallback: Nullable::Absent,
            fallback_wait_minutes: Nullable::Absent,
            window_end_of_day: Nullable::Absent,
            window_hours: Nullable::Absent,
        }
    }

    /// Preenche `fallback`.
    #[must_use]
    #[inline]
    pub fn fallback(mut self, fallback: impl Into<Nullable<SocialAssignmentFallbackKind>>) -> Self {
        self.fallback = fallback.into();
        self
    }

    /// Preenche `fallback_wait_minutes`.
    #[must_use]
    #[inline]
    pub fn fallback_wait_minutes(
        mut self,
        fallback_wait_minutes: impl Into<Nullable<i32>>,
    ) -> Self {
        self.fallback_wait_minutes = fallback_wait_minutes.into();
        self
    }

    /// Preenche `window_end_of_day`.
    #[must_use]
    #[inline]
    pub fn window_end_of_day(mut self, window_end_of_day: impl Into<Nullable<bool>>) -> Self {
        self.window_end_of_day = window_end_of_day.into();
        self
    }

    /// Preenche `window_hours`.
    #[must_use]
    #[inline]
    pub fn window_hours(mut self, window_hours: impl Into<Nullable<i32>>) -> Self {
        self.window_hours = window_hours.into();
        self
    }
}

/// Corpo de escolher a peça em destaque.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SocialSetCurrentLiveItemBody {
    /// A peça. Ausente ou vazio = nenhuma em destaque.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub item_id: Nullable<String>,
}

impl SocialSetCurrentLiveItemBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            item_id: Nullable::Absent,
        }
    }

    /// Preenche `item_id`.
    #[must_use]
    #[inline]
    pub fn item_id(mut self, item_id: impl Into<Nullable<String>>) -> Self {
        self.item_id = item_id.into();
        self
    }
}

/// Corpo de abrir uma live.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialStartLiveBody {
    /// Texto da mensagem privada. Aceita `{codigo}`, `{nome}`, `{preco}` e
    /// `{link}`. Ausente = o texto padrão em português.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub dm_template: Nullable<String>,
    /// `overlay` (faixa no vídeo, padrão) ou `showcase` (vitrine).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub mode: Nullable<String>,
    /// Base da loja para montar o link da peça quando ela não tem link
    /// próprio (`https://...`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub store_base_url: Nullable<String>,
    /// Título que a faixa mostra.
    pub title: String,
}

impl SocialStartLiveBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            dm_template: Nullable::Absent,
            mode: Nullable::Absent,
            store_base_url: Nullable::Absent,
        }
    }

    /// Preenche `dm_template`.
    #[must_use]
    #[inline]
    pub fn dm_template(mut self, dm_template: impl Into<Nullable<String>>) -> Self {
        self.dm_template = dm_template.into();
        self
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: impl Into<Nullable<String>>) -> Self {
        self.mode = mode.into();
        self
    }

    /// Preenche `store_base_url`.
    #[must_use]
    #[inline]
    pub fn store_base_url(mut self, store_base_url: impl Into<Nullable<String>>) -> Self {
        self.store_base_url = store_base_url.into();
        self
    }
}

/// Corpo do começo do vínculo pela página pública.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SocialStartPublicLinkBody {
    /// O número do aparelho, para pedir código de pareamento em vez de QR.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pairing_phone: Nullable<String>,
}

impl SocialStartPublicLinkBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            pairing_phone: Nullable::Absent,
        }
    }

    /// Preenche `pairing_phone`.
    #[must_use]
    #[inline]
    pub fn pairing_phone(mut self, pairing_phone: impl Into<Nullable<String>>) -> Self {
        self.pairing_phone = pairing_phone.into();
        self
    }
}

string_enum! {
    /// Motivo de um bloqueio: só documenta os valores, o fio é texto.
    pub enum SocialSuppressionReason {
        OptOut = "opt_out",
        Manual = "manual",
        Unreachable = "unreachable",
        Complaint = "complaint",
    }
}

string_enum! {
    /// Categoria de um template de mensagem: só documenta os valores, o fio é texto.
    pub enum SocialTemplateCategory {
        Marketing = "marketing",
        Utility = "utility",
    }
}

/// Template de mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialTemplateDto {
    /// Corpo com `{{1}}`..`{{n}}`.
    pub body: String,
    /// `marketing` ou `utility`.
    pub category: SocialTemplateCategory,
    /// Conexão por onde ele sai.
    pub connection_id: String,
    /// Criação, RFC3339.
    pub created_at: DateTime<Utc>,
    /// Os exemplos submetidos à análise.
    pub examples: Vec<String>,
    /// Rodapé; vazio quando não há.
    pub footer: String,
    /// Cabeçalho; vazio quando não há.
    pub header: String,
    /// Id.
    pub id: String,
    /// Idioma.
    pub language: String,
    /// Nome.
    pub name: String,
    /// Id no provider; vazio enquanto não foi submetido.
    pub provider_template_id: String,
    /// `draft`, `pending`, `approved`, `rejected`, `paused` ou `disabled`. Só
    /// `approved` envia.
    pub status: SocialTemplateStatus,
    /// O motivo, na recusa do provider ou na submissão que não chegou lá.
    pub status_reason: String,
    /// Última mudança, RFC3339.
    pub updated_at: DateTime<Utc>,
}

string_enum! {
    /// Estado de um template de mensagem: só documenta os valores, o fio é texto.
    pub enum SocialTemplateStatus {
        Draft = "draft",
        Pending = "pending",
        Approved = "approved",
        Rejected = "rejected",
        Paused = "paused",
        Disabled = "disabled",
    }
}

/// Página de templates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialTemplatesPageDto {
    /// Templates, mais novos primeiro.
    pub items: Vec<SocialTemplateDto>,
    /// Token da próxima página; vazio no fim.
    pub next_page_token: String,
}

impl crate::Page for SocialTemplatesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SocialTemplatesPageDto {
    type Item = SocialTemplateDto;
    fn into_items(self) -> Vec<SocialTemplateDto> {
        self.items
    }
}

/// Corpo de trocar o responsável pelo contato de uma conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialTransferContactOwnerBody {
    /// O membro que passa a responder pelo contato. Tem de estar ativo na
    /// organização da sessão.
    pub member_id: String,
}

impl SocialTransferContactOwnerBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>) -> Self {
        Self {
            member_id: member_id.into(),
        }
    }
}

/// Corpo de passar a carteira inteira de um membro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocialTransferContactPortfolioBody {
    /// De quem é a carteira.
    pub from_member_id: String,
    /// Quem recebe. Tem de estar ativo na organização da sessão e ser outra
    /// pessoa. Ausente = sem sucessor: os contatos ficam sem responsável.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub successor_member_id: Nullable<String>,
}

impl SocialTransferContactPortfolioBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(from_member_id: impl Into<String>) -> Self {
        Self {
            from_member_id: from_member_id.into(),
            successor_member_id: Nullable::Absent,
        }
    }

    /// Preenche `successor_member_id`.
    #[must_use]
    #[inline]
    pub fn successor_member_id(mut self, successor_member_id: impl Into<Nullable<String>>) -> Self {
        self.successor_member_id = successor_member_id.into();
        self
    }
}

string_enum! {
    /// Decisão diária do aquecimento: só documenta os valores, o fio é texto.
    pub enum SocialWarmupDecision {
        Promoted = "promoted",
        Held = "held",
        Demoted = "demoted",
        NoData = "no_data",
    }
}

/// Corpo de abrir o login pelo navegador da casa para uma conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct StartConnectionInstagramLoginBody {
    /// A pessoa aceita que o Instagram (Meta) pode pedir verificação,
    /// bloquear ou restringir a conta. Sem `true`, 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accept_meta_risk: Option<bool>,
}

impl StartConnectionInstagramLoginBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            accept_meta_risk: None,
        }
    }

    /// Preenche `accept_meta_risk`.
    #[must_use]
    #[inline]
    pub fn accept_meta_risk(mut self, accept_meta_risk: bool) -> Self {
        self.accept_meta_risk = Some(accept_meta_risk);
        self
    }
}

/// Corpo de abrir o login pelo navegador da casa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct StartInstagramLoginBody {
    /// A pessoa aceita que o Instagram (Meta) pode pedir verificação,
    /// bloquear ou restringir a conta. Sem `true`, 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accept_meta_risk: Option<bool>,
    /// A conta a reconectar. Ausente = conta nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub account_id: Nullable<String>,
}

impl StartInstagramLoginBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            accept_meta_risk: None,
            account_id: Nullable::Absent,
        }
    }

    /// Preenche `accept_meta_risk`.
    #[must_use]
    #[inline]
    pub fn accept_meta_risk(mut self, accept_meta_risk: bool) -> Self {
        self.accept_meta_risk = Some(accept_meta_risk);
        self
    }

    /// Preenche `account_id`.
    #[must_use]
    #[inline]
    pub fn account_id(mut self, account_id: impl Into<Nullable<String>>) -> Self {
        self.account_id = account_id.into();
        self
    }
}

/// Corpo do início de vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct StartLinkBody {
    /// Só no WhatsApp oficial: a conta comercial (WABA) do número, exigida
    /// para cadastrar template. Conferida na Meta: a conta precisa listar o
    /// número vinculado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub business_account_id: Nullable<String>,
    /// Só nos oficiais: a credencial obtida na Meta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub credential: Nullable<String>,
    /// Só no provider não oficial: pedir código de pareamento em vez de QR.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pairing_phone: Nullable<String>,
    /// Só nos oficiais: a conta no provider, o `phone_number_id` que a Meta
    /// mostra no app. É conferida na Meta com a credencial antes de a conexão
    /// ligar; vazio num revínculo reaproveita a conta já vinculada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub provider_account_id: Nullable<String>,
}

impl StartLinkBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            business_account_id: Nullable::Absent,
            credential: Nullable::Absent,
            pairing_phone: Nullable::Absent,
            provider_account_id: Nullable::Absent,
        }
    }

    /// Preenche `business_account_id`.
    #[must_use]
    #[inline]
    pub fn business_account_id(mut self, business_account_id: impl Into<Nullable<String>>) -> Self {
        self.business_account_id = business_account_id.into();
        self
    }

    /// Preenche `credential`.
    #[must_use]
    #[inline]
    pub fn credential(mut self, credential: impl Into<Nullable<String>>) -> Self {
        self.credential = credential.into();
        self
    }

    /// Preenche `pairing_phone`.
    #[must_use]
    #[inline]
    pub fn pairing_phone(mut self, pairing_phone: impl Into<Nullable<String>>) -> Self {
        self.pairing_phone = pairing_phone.into();
        self
    }

    /// Preenche `provider_account_id`.
    #[must_use]
    #[inline]
    pub fn provider_account_id(mut self, provider_account_id: impl Into<Nullable<String>>) -> Self {
        self.provider_account_id = provider_account_id.into();
        self
    }
}

/// Corpo do bloqueio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SuppressRecipientBody {
    /// E.164 ou id do perfil.
    pub identifier: String,
    /// Observação livre, para quem for ler o bloqueio depois.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// `whatsapp_cloud` | `whatsapp_baileys` | `instagram` | `facebook_page` | `instagram_session` | `telegram`.
    pub provider: SocialProvider,
    /// `opt_out` | `manual` | `unreachable` | `complaint`.
    pub reason: SocialSuppressionReason,
}

impl SuppressRecipientBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        identifier: impl Into<String>,
        provider: SocialProvider,
        reason: SocialSuppressionReason,
    ) -> Self {
        Self {
            identifier: identifier.into(),
            provider,
            reason,
            note: Nullable::Absent,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }
}

/// Um identificador bloqueado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SuppressionDto {
    /// Quando o bloqueio nasceu (RFC3339). ⚠️ Bloquear de novo alguém já
    /// bloqueado **não** move esta data: é o pedido mais antigo que vale.
    pub created_at: DateTime<Utc>,
    /// Id do bloqueio.
    pub id: String,
    /// É a **chave**: sobrevive à reimportação do contato. Quem sai, sai.
    pub identifier: String,
    /// Observação livre de quem bloqueou.
    pub note: String,
    /// `whatsapp_cloud` | `whatsapp_baileys` | `instagram` | `facebook_page` | `instagram_session` | `telegram`.
    pub provider: SocialProvider,
    /// `opt_out` | `manual` | `unreachable` | `complaint`.
    pub reason: SocialSuppressionReason,
}

/// Página de bloqueios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SuppressionsPageDto {
    /// Identificadores bloqueados.
    pub items: Vec<SuppressionDto>,
    /// Cursor **opaco** da próxima página; vazio quando acabou. O cliente
    /// devolve o que recebeu e nunca o monta.
    pub next_page_token: String,
}

impl crate::Page for SuppressionsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SuppressionsPageDto {
    type Item = SuppressionDto;
    fn into_items(self) -> Vec<SuppressionDto> {
        self.items
    }
}

/// Mudança do chamado. Campo ausente não muda; `null` em categoria ou
/// atendente tira o valor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateTicketBody {
    /// Novo atendente; `null` tira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub assigned_member_id: Nullable<String>,
    /// Nova categoria; `null` tira. Recalcula o prazo a partir da abertura.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Nova prioridade.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub priority: Nullable<String>,
    /// Novo estado (`open`, `pending`, `resolved`, `closed`). `412` para
    /// transição proibida (encerrado é final).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<HelpdeskTicketStatus>,
}

impl UpdateTicketBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            assigned_member_id: Nullable::Absent,
            category_id: Nullable::Absent,
            priority: Nullable::Absent,
            status: Nullable::Absent,
        }
    }

    /// Preenche `assigned_member_id`.
    #[must_use]
    #[inline]
    pub fn assigned_member_id(mut self, assigned_member_id: impl Into<Nullable<String>>) -> Self {
        self.assigned_member_id = assigned_member_id.into();
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `priority`.
    #[must_use]
    #[inline]
    pub fn priority(mut self, priority: impl Into<Nullable<String>>) -> Self {
        self.priority = priority.into();
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: impl Into<Nullable<HelpdeskTicketStatus>>) -> Self {
        self.status = status.into();
        self
    }
}

/// Corpo da pausa do aquecimento ativo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WarmupPausedBody {
    /// `true` suspende a emissão sem sair do aquecimento; `false` retoma.
    pub paused: bool,
}

impl WarmupPausedBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(paused: bool) -> Self {
        Self { paused }
    }
}

/// Como está o aquecimento ativo de uma conexão.
///
/// ⚠️ O que **não** está aqui é decisão, e não esquecimento: nada identifica com
/// quem o número conversa. Os pares são os outros números da mesma organização
/// e os números da casa (chips da Ferrazio, que conversam com todas as
/// organizações); devolver quais são entregaria ao cliente o telefone da casa,
/// e por ela o caminho até as outras organizações. Só a **contagem** sai.
/// Ver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WarmupStatusDto {
    /// Inscrita e emitindo. `false` com `enrolled = true` é pausa do cliente.
    pub active: bool,
    /// A conexão a que este andamento pertence.
    pub connection_id: String,
    /// "Mensagens por dia (meta)": o teto da rampa, de 2 a 60.
    pub daily_target: i32,
    /// Em que dia do aquecimento o número está, começando em 1 no dia da
    /// inscrição, no fuso da conexão. `0` fora do aquecimento.
    ///
    /// ⚠️ Não é `days_with_traffic`: pausa conta dia de calendário e não conta
    /// dia de conversa, e só o segundo decide `ready`.
    pub day_number: i32,
    /// Dias distintos em que houve tráfego.
    ///
    /// É a medida que conta: quinze dias corridos valem mais do que muita
    /// mensagem em dois dias, porque o que o provider observa é rotina.
    pub days_with_traffic: i32,
    /// Fim da janela padrão.
    pub default_window_end_minute: i32,
    /// Início da janela padrão, a de quem não escolheu.
    pub default_window_start_minute: i32,
    /// Está inscrita no aquecimento.
    pub enrolled: bool,
    /// Desde quando (RFC3339). `null` quando nunca entrou.
    pub enrolled_at: Option<DateTime<Utc>>,
    /// O número já está dentro do grupo de WhatsApp da organização. Entrar faz parte de ligar o aquecimento; entre
    /// ligar e entrar existe uma varredura, e a tela mostra "entrando".
    pub in_group: bool,
    /// Com quantos números este conversa: os outros da organização e os da
    /// casa. `0` com `enrolled = true` pede mais um número em aquecimento.
    pub peers: i32,
    /// Teto da rampa para hoje (2, 3, 5... até 24 toques). `0` fora do
    /// aquecimento. A cota do dia pode deixar sair menos que isso.
    pub ramp_touches_today: i32,
    /// O alvo foi cumprido: o número pode ir para a operação com risco menor.
    pub ready: bool,
    /// Quantos dias o alvo pede.
    pub target_days: i32,
    /// Toques de hoje ainda na fila.
    pub touches_pending_today: i32,
    /// Toques do plano de hoje, em qualquer estado (entregues, na fila,
    /// expirados e perdidos).
    pub touches_planned_today: i32,
    /// Toques entregues no total.
    pub touches_sent: i32,
    /// Toques entregues hoje.
    pub touches_today: i32,
    /// A janela foi escolhida para este número, e não herdada da padrão.
    pub window_custom: bool,
    /// Fim da janela, na mesma unidade.
    pub window_end_minute: i32,
    /// A janela de horário que vale para este número, em minutos desde a
    /// meia-noite no fuso da conexão: a escolhida, ou a padrão.
    pub window_start_minute: i32,
}

/// Corpo da meta diária do aquecimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WarmupTargetBody {
    /// "Mensagens por dia (meta)", de 2 a 60.
    pub daily_target: i32,
}

impl WarmupTargetBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(daily_target: i32) -> Self {
        Self { daily_target }
    }
}

/// Corpo da janela de horário do aquecimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct WarmupWindowBody {
    /// Última mensagem do dia, na mesma unidade.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub end_minute: Nullable<i32>,
    /// Primeira mensagem do dia, em minutos desde a meia-noite no fuso da
    /// conexão (`540` = 09:00). Ausente junto com `end_minute` = volta à
    /// janela padrão.
    ///
    /// A regra da janela (até 23:59, pelo menos duas horas) é do
    /// `social_media`, e não daqui.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub start_minute: Nullable<i32>,
}

impl WarmupWindowBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            end_minute: Nullable::Absent,
            start_minute: Nullable::Absent,
        }
    }

    /// Preenche `end_minute`.
    #[must_use]
    #[inline]
    pub fn end_minute(mut self, end_minute: impl Into<Nullable<i32>>) -> Self {
        self.end_minute = end_minute.into();
        self
    }

    /// Preenche `start_minute`.
    #[must_use]
    #[inline]
    pub fn start_minute(mut self, start_minute: impl Into<Nullable<i32>>) -> Self {
        self.start_minute = start_minute.into();
        self
    }
}

/// O que o SDK da Meta precisa para abrir o cadastro. Nada aqui é segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WhatsappSignupConfigDto {
    /// Id do App na Meta.
    pub app_id: String,
    /// A configuração do Embedded Signup.
    pub config_id: String,
    /// `false` = o ambiente não tem o cadastro ligado; a tela esconde o botão.
    pub enabled: bool,
    /// Versão da Graph (`v26.0`).
    pub graph_version: String,
}
