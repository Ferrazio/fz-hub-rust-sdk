//! Rotas do módulo `social`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AddNoteBody, Agent, AgentAddDocumentBody, AgentCompanyProfile, AgentDocument,
    AgentDocumentMarkdown, AgentDraft, AgentModelBody, AgentSearchBody, AgentSearchResult,
    AgentSetStatusBody, AgentSettingsBody, AgentSettingsDto, AgentSimulateBody, AgentSimulation,
    AiChainDto, ArticleBody, AssignConversationBody, BotRule, BotRuleDraft, BotTestBody,
    BotTestResult, CompleteWhatsappSignupBody, ConnectionAgentBody, ConnectionAiAgent,
    ConnectionDto, ConversationDto, CreateConnectionBody, CreateLabelBody, EntryBody,
    FinishMetaLoginBody, HelpdeskArticleDto, HelpdeskCategoryBody, HelpdeskCategoryDto,
    HelpdeskTicketDto, InboxSlaDto, InstagramLoginDto, InstagramSessionDto, InstagramSessionsDto,
    InteractionDto, LabelDto, LabelsDto, LinkChallengeDto, LinkContactPersonBody, MarkReadBody,
    MarkReadResultDto, MediaDto, MessageDto, MetaLoginDto, ModerateCommentBody,
    MuteConversationBody, NoteDto, OpenConversationBody, OpenTicketBody, OptOutSettingsDto,
    PauseConnectionBody, PrivacyRequestStatusDto, QuickRepliesDto, QuickReplyDto, RatingBody,
    ReactionBody, RenameConnectionBody, ReplyToCommentBody, SaveInstagramSessionBody,
    SaveOptOutSettingsBody, SaveQuickReplyBody, SelectMetaLoginPageBody,
    SendInstagramLoginInputBody, SendMessageBody, SetConnectionCapsBody, SetConnectionServiceBody,
    SetConnectionUsagesBody, SetConversationLabelsBody, SetConversationStatusBody,
    SocialAddLiveItemBody, SocialAdoptOrphanedContactsBody, SocialAssignmentPoliciesDto,
    SocialAssignmentPolicyDeletedDto, SocialAssignmentPolicyDto, SocialContactOwnerDetailDto,
    SocialContactPortfolioMoveDto, SocialCreatePostBody, SocialCreatePublicLinkBody,
    SocialCreateTemplateBody, SocialForwardMessageBody, SocialLiveItemDto, SocialLiveRequestsDto,
    SocialLiveSessionDetailDto, SocialLiveSessionDto, SocialLiveSessionWithTokenDto,
    SocialLiveSessionsDto, SocialPostDto, SocialPostFormatsDto, SocialPublicConnectionLinkDto,
    SocialPublicLinkCreatedDto, SocialPublicLinkDto, SocialPublicLinksDto, SocialPublicLiveDto,
    SocialReplyPrivateBody, SocialSchedulePostBody, SocialSendRoutesDto, SocialServiceSessionsDto,
    SocialSetAssignmentPolicyBody, SocialSetCurrentLiveItemBody, SocialStartLiveBody,
    SocialStartPublicLinkBody, SocialTemplateDto, SocialTransferContactOwnerBody,
    SocialTransferContactPortfolioBody, StartConnectionInstagramLoginBody, StartInstagramLoginBody,
    StartLinkBody, SuppressRecipientBody, SuppressionDto, UpdateDocumentMarkdown, UpdateTicketBody,
    WarmupPausedBody, WarmupStatusDto, WarmupTargetBody, WarmupWindowBody, WhatsappSignupConfigDto,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `social`. Acesso: `fz.social()`.
#[derive(Debug, Clone)]
pub struct Social(pub(crate) Ferrazio);

impl Social {
    /// Rotas de `social.ai`.
    pub fn ai(&self) -> Ai {
        Ai(self.0.clone())
    }

    /// Rotas de `social.ai_agents`.
    pub fn ai_agents(&self) -> AiAgentsRoot {
        AiAgentsRoot(self.0.clone())
    }

    /// Rotas de `social.bot`.
    pub fn bot(&self) -> Bot {
        Bot(self.0.clone())
    }

    /// Rotas de `social.helpdesk`.
    pub fn helpdesk(&self) -> Helpdesk {
        Helpdesk(self.0.clone())
    }

    /// Rotas de `social.public`.
    pub fn public(&self) -> Public {
        Public(self.0.clone())
    }

    /// Acrescenta uma peça do catálogo à live.
    ///
    /// Nome e preço vêm do catálogo. Código repetido na mesma live responde `409`.
    ///
    /// - `id`: Id da live
    ///
    /// Rota: `POST /v1/social/live-sessions/{id}/items`
    #[inline]
    pub fn add_live_item(&self, id: &str, body: &SocialAddLiveItemBody) -> Call<SocialLiveItemDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/live-sessions/{id}/items",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Anota algo na conversa, para a equipe.
    ///
    /// ⚠️ **Nunca sai para o contato.**
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/social/conversations/{id}/notes`
    #[inline]
    pub fn add_note(&self, id: &str, body: &AddNoteBody) -> Call<NoteDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/conversations/{id}/notes",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Dá a um membro os contatos sem responsável.
    ///
    /// Todos os da organização, ou só os que eram de um membro. Com `complete`
    /// falso, ou se o pedido estourar o tempo, repita o mesmo pedido.
    ///
    /// Rota: `POST /v1/social/contact-owners/adopt`
    #[inline]
    pub fn adopt_orphaned_contacts(
        &self,
        body: &SocialAdoptOrphanedContactsBody,
    ) -> Call<SocialContactPortfolioMoveDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/contact-owners/adopt",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Arquiva a conversa **para quem pede**.
    ///
    /// Pessoal: o colega continua vendo a conversa na caixa dele. Mensagem nova
    /// não tira do arquivo; só `DELETE` devolve.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PUT /v1/social/conversations/{id}/archive`
    #[inline]
    pub fn archive_conversation(&self, id: &str) -> Call<ConversationDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/conversations/{id}/archive",
            &[&id],
        )
    }

    /// Diz quem está atendendo, ou transfere para uma equipe.
    ///
    /// A equipe é uma unidade organizacional do IAM. Só `unit_id`: a conversa vai
    /// para a fila da equipe (sem atendente); com `member_id` também, para o
    /// atendente dentro dela; só `member_id`: troca o atendente e a equipe fica;
    /// corpo vazio: fila geral.
    ///
    /// ⚠️ **Atribuir não é travar.** Duas pessoas atendendo a mesma conversa é o
    /// problema que a atribuição resolve, e resolve mostrando quem pegou, não
    /// impedindo a outra de escrever: um travamento de verdade precisaria de
    /// expiração, e uma conversa travada por alguém que foi almoçar é pior para o
    /// cliente do que duas respostas.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/social/conversations/{id}/assign`
    #[inline]
    pub fn assign_conversation(
        &self,
        id: &str,
        body: &AssignConversationBody,
    ) -> Call<ConversationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/conversations/{id}/assign",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Abre o "Entrar com Facebook" da conexão.
    ///
    /// A tela manda o navegador para `authorize_url`; a Meta devolve a pessoa na
    /// rota pública de volta, que a leva de novo para a tela de Conexões.
    ///
    /// - `id`: Id da conexao (Instagram ou Pagina do Facebook)
    ///
    /// Rota: `POST /v1/social/connections/{id}/meta-login`
    #[inline]
    pub fn begin_meta_login(&self, id: &str) -> Call<MetaLoginDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/meta-login",
            &[&id],
        )
    }

    /// Fecha o navegador do login da conexão sem guardar nada.
    ///
    /// Pode ser repetido sem efeito novo.
    ///
    /// - `id`: Id da conexao instagram_session
    /// - `login_id`: Id do login
    ///
    /// Rota: `DELETE /v1/social/connections/{id}/instagram-login/{login_id}`
    #[inline]
    pub fn cancel_connection_instagram_login(
        &self,
        id: &str,
        login_id: &str,
    ) -> Call<InstagramLoginDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/connections/{id}/instagram-login/{login_id}",
            &[&id, &login_id],
        )
    }

    /// Fecha o navegador sem guardar nada.
    ///
    /// Pode ser repetido sem efeito novo. Nenhuma sessão do Instagram fica
    /// guardada.
    ///
    /// - `id`: Id do login
    ///
    /// Rota: `DELETE /v1/social/instagram-session/login/{id}`
    #[inline]
    pub fn cancel_instagram_login(&self, id: &str) -> Call<InstagramLoginDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/instagram-session/login/{id}",
            &[&id],
        )
    }

    /// Tira da fila os destinos que ainda não começaram a sair.
    ///
    /// Com `connection_id`, só aquele destino; sem, todos os que ainda podem mudar.
    /// O post fica gravado, com as imagens. Publicado não se cancela por aqui:
    /// apagar do perfil é na rede.
    ///
    /// - `id`: Id do post
    ///
    /// Rota: `POST /v1/social/posts/{id}/cancel`
    #[inline]
    pub fn cancel_post(&self, id: &str) -> ops::CancelPost {
        ops::CancelPost(Call::json(
            &self.0,
            Method::POST,
            "/v1/social/posts/{id}/cancel",
            &[&id],
        ))
    }

    /// O fim do cadastro do WhatsApp pela Meta.
    ///
    /// O código vira token no servidor; o WABA e o número que o navegador mandou
    /// só valem se o próprio token os alcança. O número novo é registrado na
    /// Cloud API e o App é assinado nos eventos do WABA. O token nunca volta na
    /// resposta.
    ///
    /// - `id`: Id da conexao whatsapp_cloud
    ///
    /// Rota: `POST /v1/social/connections/{id}/whatsapp-signup`
    #[inline]
    pub fn complete_whatsapp_signup(
        &self,
        id: &str,
        body: &CompleteWhatsappSignupBody,
    ) -> Call<ConnectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/whatsapp-signup",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cria uma conexão.
    ///
    /// Ela nasce `pending`: cadastrada e **sem credencial**. O relógio do
    /// aquecimento não começa aqui, começa no pareamento - um número cadastrado há
    /// um mês e pareado ontem está no ar há um dia, e contar do cadastro liberaria
    /// um teto alto para um chip novo.
    ///
    /// Rota: `POST /v1/social/connections`
    #[inline]
    pub fn create_connection(&self, body: &CreateConnectionBody) -> Call<ConnectionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/connections", &[]);
        call.set_json(body);
        call
    }

    /// Cria uma etiqueta.
    ///
    /// O nome é único por tenant, sem diferenciar maiúscula, minúscula nem espaço
    /// nas pontas: é o que impede `urgente`, `URGENTE` e `Urgente ` de viverem na
    /// mesma fila e o filtro de deixar de significar alguma coisa. A cor vai em
    /// `#rrggbb`.
    ///
    /// Rota: `POST /v1/social/labels`
    #[inline]
    pub fn create_label(&self, body: &CreateLabelBody) -> Call<LabelDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/labels", &[]);
        call.set_json(body);
        call
    }

    /// Monta um post para uma ou mais conexões (Instagram, Página do Facebook),
    /// rascunho ou já agendado.
    ///
    /// Escreve uma vez e sai em todas: cada conexão vira um destino com fila,
    /// tentativas e estado próprios. Um destino que falha não segura
    /// os outros.
    ///
    /// Os arquivos são copiados do cofre na hora, com a permissão de quem monta: o
    /// post publica a cópia, e apagar o original depois não o derruba. Imagem PNG
    /// ou WebP vira JPEG na cópia.
    ///
    /// Com chave de idempotência (no corpo ou no cabeçalho), o clique duplo e a
    /// repetição depois de resposta perdida devolvem o post já criado em vez de
    /// criar outro.
    ///
    /// Rota: `POST /v1/social/posts`
    #[inline]
    pub fn create_post(&self, body: &SocialCreatePostBody) -> ops::CreatePost {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/posts", &[]);
        call.set_json(body);
        ops::CreatePost(call)
    }

    /// Cria um link público de vínculo.
    ///
    /// Só no WhatsApp não oficial. Quem abre o link vê só o QR (ou o código) e a
    /// situação da conexão, e vincula o próprio aparelho sem conta. O token volta
    /// **uma vez**; depois só o hash existe.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `POST /v1/social/connections/{id}/public-links`
    #[inline]
    pub fn create_public_link(
        &self,
        id: &str,
        body: &SocialCreatePublicLinkBody,
    ) -> Call<SocialPublicLinkCreatedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/public-links",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cadastra um template e o submete à análise do provider.
    ///
    /// O estado muda depois pelo que o provider decidir: o webhook traz a decisão,
    /// e `POST /v1/social/templates/{id}/refresh` consulta quando ele não trouxe.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `POST /v1/social/connections/{id}/templates`
    #[inline]
    pub fn create_template(
        &self,
        id: &str,
        body: &SocialCreateTemplateBody,
    ) -> Call<SocialTemplateDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/templates",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Apaga a regra de atendimento de um canal ou de uma unidade.
    ///
    /// O canal ou a unidade volta a seguir a regra da organização.
    ///
    /// - `scope_kind`: `connection` (canal) ou `unit` (unidade)
    /// - `scope_id`: Id do canal ou da unidade
    ///
    /// Rota: `DELETE /v1/social/assignment-policies/{scope_kind}/{scope_id}`
    #[inline]
    pub fn delete_assignment_policy(
        &self,
        scope_kind: &str,
        scope_id: &str,
    ) -> Call<SocialAssignmentPolicyDeletedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/assignment-policies/{scope_kind}/{scope_id}",
            &[&scope_kind, &scope_id],
        )
    }

    /// Apaga o cadastro de uma conexão que nunca operou.
    ///
    /// ⚠️ Serve para o cadastro errado (nome trocado, provider errado, teste que
    /// ninguém usou) e **só** para ele: uma conexão que já vinculou uma vez é
    /// recusada com `409`, porque conversa, mensagem, post e saúde pendurados nela
    /// cairiam junto. Tirar de operação é `POST /v1/social/connections/{id}/unlink`.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `DELETE /v1/social/connections/{id}`
    #[inline]
    pub fn delete_connection(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/social/connections/{id}",
            &[&id],
        )
    }

    /// Desconecta uma conta do Instagram da organização.
    ///
    /// Apaga o cookie cifrado e tira a conta do pool; as outras seguem.
    /// Idempotente.
    ///
    /// - `account_id`: A conta do pool
    ///
    /// Rota: `DELETE /v1/social/instagram-session/{account_id}`
    #[inline]
    pub fn delete_instagram_session(&self, account_id: &str) -> Call<InstagramSessionDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/instagram-session/{account_id}",
            &[&account_id],
        )
    }

    /// Apaga uma etiqueta.
    ///
    /// ⚠️ Some também das conversas que a tinham. O histórico do fio não muda: a
    /// etiqueta é do presente da operação, não do que foi dito.
    ///
    /// - `id`: Id da etiqueta
    ///
    /// Rota: `DELETE /v1/social/labels/{id}`
    #[inline]
    pub fn delete_label(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/social/labels/{id}", &[&id])
    }

    /// Apaga uma nota interna.
    ///
    /// : só quem a escreveu. A nota fica no fio da equipe como apagada,
    /// sem o texto e sem as menções.
    ///
    /// - `id`: Id da nota
    ///
    /// Rota: `DELETE /v1/social/notes/{id}`
    #[inline]
    pub fn delete_note(&self, id: &str) -> Call<NoteDto> {
        Call::json(&self.0, Method::DELETE, "/v1/social/notes/{id}", &[&id])
    }

    /// Apaga a regra de atendimento da organização.
    ///
    /// Canal ou unidade com regra própria segue com a dele; o resto volta à
    /// atribuição manual.
    ///
    /// Rota: `DELETE /v1/social/assignment-policies/organization`
    #[inline]
    pub fn delete_organization_assignment_policy(&self) -> Call<SocialAssignmentPolicyDeletedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/assignment-policies/organization",
            &[],
        )
    }

    /// Apaga uma resposta pronta.
    ///
    /// Some do seletor de todo mundo do escopo. O que já foi enviado com ela não
    /// muda: a mensagem no fio é o que foi dito, não um atalho para um texto que
    /// pode mudar depois.
    ///
    /// - `id`: Id da resposta pronta
    ///
    /// Rota: `DELETE /v1/social/quick-replies/{id}`
    #[inline]
    pub fn delete_quick_reply(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/social/quick-replies/{id}",
            &[&id],
        )
    }

    /// Edita uma nota interna.
    ///
    /// : só quem a escreveu, e só enquanto não foi apagada. Troca o texto
    /// e as menções; quem entra na menção agora é avisado no sininho, quem já
    /// tinha sido avisado por esta nota não é de novo.
    ///
    /// - `id`: Id da nota
    ///
    /// Rota: `PATCH /v1/social/notes/{id}`
    #[inline]
    pub fn edit_note(&self, id: &str, body: &AddNoteBody) -> Call<NoteDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/social/notes/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Encerra a live. A faixa passa a mostrar `ended` e os
    /// comentários deixam de virar mensagem.
    ///
    /// Encerrar de novo uma live já encerrada não muda nada.
    ///
    /// - `id`: Id da live
    ///
    /// Rota: `POST /v1/social/live-sessions/{id}/end`
    #[inline]
    pub fn end_live_session(&self, id: &str) -> Call<SocialLiveSessionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/live-sessions/{id}/end",
            &[&id],
        )
    }

    /// Coloca o número para aquecer.
    ///
    /// O aquecimento ativo é a plataforma gerando conversa real para o chip novo ter
    /// o que mostrar antes do primeiro cliente. Só vale para o canal **não oficial**
    /// (`whatsapp_baileys`): número oficial já nasce dentro de uma conta verificada,
    /// e cada mensagem sintética seria uma conversa cobrada.
    ///
    /// ⚠️ Chamar de novo numa conexão pausada **retoma**, e não dá erro: é o mesmo
    /// botão da tela.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `POST /v1/social/connections/{id}/warmup`
    #[inline]
    pub fn enroll_warmup(&self, id: &str) -> Call<WarmupStatusDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/warmup",
            &[&id],
        )
    }

    /// Procura um atendimento pelo protocolo.
    ///
    /// Só na organização da sessão. Protocolo que não existe devolve a lista vazia.
    ///
    /// Rota: `GET /v1/social/service-sessions`
    #[inline]
    pub fn find_service_sessions_by_protocol(
        &self,
        protocol: &str,
    ) -> Call<SocialServiceSessionsDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/social/service-sessions", &[]);
        call.set_query("protocol", &protocol);
        call
    }

    /// Termina o "Entrar com Facebook" com o bilhete da volta.
    ///
    /// A volta da Meta (sem sessão) não troca o código: ela o guarda e manda a
    /// tela de Conexões com `?meta_login=<id>&ticket=<bilhete>`. A tela, com a
    /// sessão, chama esta rota. Só a pessoa que abriu o login, no mesmo tenant e
    /// na mesma organização, gasta o bilhete, e uma vez só; aí o código vira o
    /// token, as permissões são conferidas e as Páginas são gravadas. Quem manda
    /// a URL da Meta para outra pessoa nunca recebe o bilhete, e a sessão da outra
    /// pessoa é recusada com o mesmo 404 do bilhete vencido.
    ///
    /// - `id`: Id do login, como veio em ?meta_login=
    ///
    /// Rota: `POST /v1/social/meta-logins/{id}/finish`
    #[inline]
    pub fn finish_meta_login(&self, id: &str, body: &FinishMetaLoginBody) -> Call<MetaLoginDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/meta-logins/{id}/finish",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Encaminha uma mensagem para outra conversa.
    ///
    /// Texto e anexo saem de novo pela conexão da conversa de destino, com as
    /// portas do envio comum (cota, janela, bloqueio, conexão pronta). O anexo
    /// recebido é trazido do provider para o cofre antes de sair.
    ///
    /// - `id`: Id da mensagem a encaminhar
    ///
    /// Rota: `POST /v1/social/messages/{id}/forward`
    #[inline]
    pub fn forward_message(
        &self,
        id: &str,
        body: &SocialForwardMessageBody,
    ) -> ops::ForwardMessage {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/messages/{id}/forward",
            &[&id],
        );
        call.set_json(body);
        ops::ForwardMessage(call)
    }

    /// Uma conexão pelo id.
    ///
    /// Conexão de outro tenant responde **404**, nunca 403: distinguir os dois
    /// confirmaria a existência de um número alheio.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}`
    #[inline]
    pub fn get_connection(&self, id: &str) -> ops::GetConnection {
        ops::GetConnection(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}",
            &[&id],
        ))
    }

    /// O estado do login da conexão e a tela do navegador.
    ///
    /// Igual ao do pool, mas só alcança o login aberto por esta conexão.
    ///
    /// - `id`: Id da conexao instagram_session
    /// - `login_id`: Id do login
    ///
    /// Rota: `GET /v1/social/connections/{id}/instagram-login/{login_id}`
    #[inline]
    pub fn get_connection_instagram_login(
        &self,
        id: &str,
        login_id: &str,
    ) -> ops::GetConnectionInstagramLogin {
        ops::GetConnectionInstagramLogin(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/instagram-login/{login_id}",
            &[&id, &login_id],
        ))
    }

    /// O responsável pelo contato de uma conversa.
    ///
    /// Traz também as trocas de responsável. Contato que nunca teve responsável
    /// sai com `owner_member_id` e `updated_at` nulos.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/social/conversations/{id}/contact-owner`
    #[inline]
    pub fn get_contact_owner(&self, id: &str) -> Call<SocialContactOwnerDetailDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/conversations/{id}/contact-owner",
            &[&id],
        )
    }

    /// Uma conversa pelo id.
    ///
    /// Traz o cabeçalho e o contato, não as mensagens: estas vêm paginadas em
    /// `GET /v1/social/conversations/{id}/messages`, porque uma conversa antiga tem
    /// milhares delas e ninguém abre a tela para ler todas.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/social/conversations/{id}`
    #[inline]
    pub fn get_conversation(&self, id: &str) -> Call<ConversationDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/conversations/{id}",
            &[&id],
        )
    }

    /// O estado do login e a tela do navegador.
    ///
    /// A tela pergunta a cada segundo e recebe a imagem do navegador quando ela
    /// mudou. Sem pergunta por um minuto, o login é dado por abandonado.
    ///
    /// - `id`: Id do login
    ///
    /// Rota: `GET /v1/social/instagram-session/login/{id}`
    #[inline]
    pub fn get_instagram_login(&self, id: &str) -> ops::GetInstagramLogin {
        ops::GetInstagramLogin(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/instagram-session/login/{id}",
            &[&id],
        ))
    }

    /// O desafio corrente do vínculo.
    ///
    /// ⚠️ **A tela pergunta em laço**, e é decisão: não há
    /// WebSocket nem SSE na plataforma. Envelope vazio significa "ainda não há
    /// desafio", e não 404: o pareamento é uma tela que espera, e um 404 no meio da
    /// espera pareceria erro.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/link`
    #[inline]
    pub fn get_link_challenge(&self, id: &str) -> Call<LinkChallengeDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/link",
            &[&id],
        )
    }

    /// Uma live com as peças.
    ///
    /// Vem a sessão com as peças ativas. O token da faixa não volta aqui.
    ///
    /// - `id`: Id da live
    ///
    /// Rota: `GET /v1/social/live-sessions/{id}`
    #[inline]
    pub fn get_live_session(&self, id: &str) -> Call<SocialLiveSessionDetailDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/live-sessions/{id}",
            &[&id],
        )
    }

    /// Descreve o anexo de uma mensagem, sem buscar nada no provider.
    ///
    /// Os bytes saem por `get_message_media_content`.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `GET /v1/social/messages/{id}/media`
    #[inline]
    pub fn get_message_media(&self, id: &str) -> Call<MediaDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/messages/{id}/media",
            &[&id],
        )
    }

    /// Repassa os bytes do anexo de uma mensagem.
    ///
    /// A mídia **recebida** sai do provider a cada abertura e não é gravada no
    /// `archive`: quem guarda é o navegador de quem abriu, pelo
    /// `Cache-Control` desta resposta. A mídia que já estava no cofre (o anexo
    /// enviado, e o recebido antes desta regra) sai de lá pelo mesmo caminho.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `GET /v1/social/messages/{id}/media/content`
    #[inline]
    pub fn get_message_media_content(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/social/messages/{id}/media/content",
            &[&id],
        )
    }

    /// O login em curso, para a tela mostrar as Páginas.
    ///
    /// Depois da volta da Meta a tela lê o login: as Páginas que servem para a
    /// conexão, as permissões que faltaram e o motivo da falha, se houve.
    ///
    /// - `id`: Id do login
    ///
    /// Rota: `GET /v1/social/meta-logins/{id}`
    #[inline]
    pub fn get_meta_login(&self, id: &str) -> Call<MetaLoginDto> {
        Call::json(&self.0, Method::GET, "/v1/social/meta-logins/{id}", &[&id])
    }

    /// O descadastro automático da organização.
    ///
    /// Quem nunca salvou recebe o padrão (`customized = false`): ligado, com as
    /// frases de sempre ("não quero", "não fale mais comigo", "bloqueado"...) e
    /// sem despedida.
    ///
    /// Rota: `GET /v1/social/opt-out`
    #[inline]
    pub fn get_opt_out_settings(&self) -> Call<OptOutSettingsDto> {
        Call::json(&self.0, Method::GET, "/v1/social/opt-out", &[])
    }

    /// Um post pelo id.
    ///
    /// Traz as imagens na ordem do carrossel e, por destino, o estado, as
    /// tentativas e, quando a fila desistiu, o motivo. O id do contêiner na Meta não sai daqui.
    ///
    /// - `id`: Id do post
    ///
    /// Rota: `GET /v1/social/posts/{id}`
    #[inline]
    pub fn get_post(&self, id: &str) -> Call<SocialPostDto> {
        Call::json(&self.0, Method::GET, "/v1/social/posts/{id}", &[&id])
    }

    /// Um template pelo id.
    ///
    /// Corpo, cabeçalho, rodapé, exemplos e o estado no provider. O estado só muda
    /// pelo que o provider diz: pelo webhook ou pela releitura.
    ///
    /// - `id`: Id do template
    ///
    /// Rota: `GET /v1/social/templates/{id}`
    #[inline]
    pub fn get_template(&self, id: &str) -> Call<SocialTemplateDto> {
        Call::json(&self.0, Method::GET, "/v1/social/templates/{id}", &[&id])
    }

    /// Em que pé está o aquecimento deste número.
    ///
    /// Com a cota de hoje (`GET /v1/social/connections/{id}`), responde as duas
    /// perguntas do cliente: quanto ainda posso enviar hoje, e quando este número
    /// estará pronto.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/warmup`
    #[inline]
    pub fn get_warmup(&self, id: &str) -> Call<WarmupStatusDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/warmup",
            &[&id],
        )
    }

    /// A configuração do cadastro do WhatsApp pela Meta.
    ///
    /// O id do App, a configuração do Embedded Signup e a versão da Graph: o que
    /// o SDK da Meta precisa no navegador. O segredo do App nunca sai daqui.
    ///
    /// Rota: `GET /v1/social/whatsapp-signup`
    #[inline]
    pub fn get_whatsapp_signup_config(&self) -> Call<WhatsappSignupConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/social/whatsapp-signup", &[])
    }

    /// Ignora a conversa **para a equipe toda**: o arquivo de todos.
    ///
    /// Sai da caixa de cada membro e aparece nas arquivadas de cada um. Mensagem
    /// nova não desfaz; só `DELETE` devolve.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PUT /v1/social/conversations/{id}/ignore`
    #[inline]
    pub fn ignore_conversation(&self, id: &str) -> Call<ConversationDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/conversations/{id}/ignore",
            &[&id],
        )
    }

    /// O retrato de SLA da caixa de entrada.
    ///
    /// Duas perguntas numa resposta: **o que está estourando agora**
    /// (`waiting`/`breaching`/`oldest_wait_seconds`), que é a que faz alguém agir, e
    /// **como o time foi na semana** (as duas médias), que é a que diz se o time dá
    /// conta. Separá-las em duas telas faria a segunda nunca ser aberta.
    ///
    /// ⚠️ As médias são das conversas **encerradas** na janela. Uma conversa aberta
    /// e sem resposta não tem tempo de primeira resposta, e contá-la como zero faria
    /// o número melhorar quanto pior fosse o atendimento.
    ///
    /// Rota: `GET /v1/social/inbox/sla`
    #[inline]
    pub fn inbox_sla(&self) -> Call<InboxSlaDto> {
        Call::json(&self.0, Method::GET, "/v1/social/inbox/sla", &[])
    }

    /// Desliga o aquecimento e limpa a fila pendente dos dois lados.
    ///
    /// ⚠️ Sair não é pausar: o número deixa o aquecimento e sai do grupo de
    /// WhatsApp da organização na varredura seguinte, e religar depois começa a
    /// contagem de dias do zero. A resposta ainda traz os dias acumulados, que é
    /// justamente o que se perde.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `DELETE /v1/social/connections/{id}/warmup`
    #[inline]
    pub fn leave_warmup(&self, id: &str) -> Call<WarmupStatusDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/connections/{id}/warmup",
            &[&id],
        )
    }

    /// Liga o contato da conversa a uma pessoa do cadastro, ou cria a pessoa com
    /// o nome e o telefone do contato.
    ///
    /// Criar é idempotente: repetir devolve a mesma pessoa, porque o cadastro a
    /// reconhece pela referência do contato.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/social/conversations/{id}/person`
    #[inline]
    pub fn link_contact_person(
        &self,
        id: &str,
        body: &LinkContactPersonBody,
    ) -> Call<ConversationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/conversations/{id}/person",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// As regras de atendimento da organização.
    ///
    /// A regra diz quem recebe a conversa do cliente que volta. Vale a mais
    /// específica: a do canal ou da unidade no lugar da regra da organização.
    ///
    /// Rota: `GET /v1/social/assignment-policies`
    #[inline]
    pub fn list_assignment_policies(&self) -> Call<SocialAssignmentPoliciesDto> {
        Call::json(&self.0, Method::GET, "/v1/social/assignment-policies", &[])
    }

    /// O histórico de status da conexão.
    ///
    /// É o que responde "por que este número parou" meses depois, quando o log já
    /// expirou.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/events`
    #[inline]
    pub fn list_connection_events(&self, id: &str) -> ops::ListConnectionEvents {
        ops::ListConnectionEvents(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/events",
            &[&id],
        ))
    }

    /// A saúde gravada dia a dia: decisão do aquecimento, degrau e motivo.
    ///
    /// Com a cota de hoje (`GET /v1/social/connections/{id}`) e o histórico de
    /// status (`/events`), é o painel da conexão.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/health`
    #[inline]
    pub fn list_connection_health(&self, id: &str) -> ops::ListConnectionHealth {
        ops::ListConnectionHealth(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/health",
            &[&id],
        ))
    }

    /// Lista as conexões do escopo.
    ///
    /// Ordenada por criação, mais nova primeiro, e filtrável por provider e por
    /// status. É a tela de "meus números": cada linha traz o estado do momento, o
    /// contador de falhas seguidas e a cota do dia, para que a pessoa veja **por
    /// que** um número parou sem ter que abrir a conexão.
    ///
    /// Rota: `GET /v1/social/connections`
    #[inline]
    pub fn list_connections(&self) -> ops::ListConnections {
        ops::ListConnections(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections",
            &[],
        ))
    }

    /// A carteira de contatos da organização.
    ///
    /// Filtra por responsável ou pelos contatos sem responsável. Contato que nunca
    /// teve responsável não aparece.
    ///
    /// O nome, o endereço e a conversa mais recente do contato só vêm para quem
    /// também tem `social.conversation.read`; sem ela, os três são `null`.
    ///
    /// Rota: `GET /v1/social/contact-owners`
    #[inline]
    pub fn list_contact_owners(&self) -> ops::ListContactOwners {
        ops::ListContactOwners(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/contact-owners",
            &[],
        ))
    }

    /// O inbox.
    ///
    /// Conversas do escopo, a que se mexeu por último primeiro, filtráveis por
    /// conexão, por responsável e por "só as não lidas". A ordenação usa a última
    /// mensagem em **qualquer** direção: a conversa em que só nós falamos hoje
    /// ainda aconteceu hoje, e some do topo quem só recebeu resposta ontem.
    ///
    /// Rota: `GET /v1/social/conversations`
    #[inline]
    pub fn list_conversations(&self) -> ops::ListConversations {
        ops::ListConversations(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/conversations",
            &[],
        ))
    }

    /// Os atendimentos de uma conversa, com o protocolo de cada um.
    ///
    /// Do mais novo para o mais velho; o que tem `closed_at` nulo está aberto.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/social/conversations/{id}/service-sessions`
    #[inline]
    pub fn list_conversation_service_sessions(
        &self,
        id: &str,
    ) -> ops::ListConversationServiceSessions {
        ops::ListConversationServiceSessions(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/conversations/{id}/service-sessions",
            &[&id],
        ))
    }

    /// As contas do Instagram da organização: status e conta, nunca o cookie.
    ///
    /// Na ordem em que entraram, no máximo 10. Vazia quando a organização ainda
    /// não conectou nenhuma.
    ///
    /// Rota: `GET /v1/social/instagram-session`
    #[inline]
    pub fn list_instagram_sessions(&self) -> Call<InstagramSessionsDto> {
        Call::json(&self.0, Method::GET, "/v1/social/instagram-session", &[])
    }

    /// A fila de comentários.
    ///
    /// Comentário não é conversa: é público, mora no post e na maioria das vezes se
    /// resolve sem resposta nenhuma. Por isso fila própria, e não uma aba do inbox.
    ///
    /// Rota: `GET /v1/social/interactions`
    #[inline]
    pub fn list_interactions(&self) -> ops::ListInteractions {
        ops::ListInteractions(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/interactions",
            &[],
        ))
    }

    /// As etiquetas do tenant.
    ///
    /// São do tenant e não texto livre por conversa: texto livre vira `urgente`,
    /// `URGENTE` e `Urgente ` na mesma fila, e o filtro para de significar algo.
    ///
    /// Rota: `GET /v1/social/labels`
    #[inline]
    pub fn list_labels(&self) -> Call<LabelsDto> {
        Call::json(&self.0, Method::GET, "/v1/social/labels", &[])
    }

    /// Os pedidos da live, com o desfecho da mensagem privada.
    ///
    /// Até 500, do mais novo ao mais antigo.
    ///
    /// - `id`: Id da live
    ///
    /// Rota: `GET /v1/social/live-sessions/{id}/requests`
    #[inline]
    pub fn list_live_requests(&self, id: &str) -> Call<SocialLiveRequestsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/live-sessions/{id}/requests",
            &[&id],
        )
    }

    /// As lives de uma conexão.
    ///
    /// Até 50, da mais nova à mais antiga. O token da faixa não volta aqui.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/live-sessions`
    #[inline]
    pub fn list_live_sessions(&self, id: &str) -> Call<SocialLiveSessionsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/live-sessions",
            &[&id],
        )
    }

    /// O fio de uma conversa.
    ///
    /// Ordenado pelo momento **no provider**, e não pela hora de chegada: entrega
    /// atrasada é normal, e ordenar por chegada embaralharia a conversa exatamente
    /// no incidente em que o atendente mais precisa dela em ordem.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/social/conversations/{id}/messages`
    #[inline]
    pub fn list_messages(&self, id: &str) -> ops::ListMessages {
        ops::ListMessages(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/conversations/{id}/messages",
            &[&id],
        ))
    }

    /// As notas internas de uma conversa.
    ///
    /// Lê quem lê a conversa (`social.conversation.read`), e não só quem anota: a
    /// nota existe para o próximo atendente, e quem apenas consulta o inbox também
    /// precisa saber o que a equipe combinou com o contato.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/social/conversations/{id}/notes`
    #[inline]
    pub fn list_notes(&self, id: &str) -> ops::ListNotes {
        ops::ListNotes(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/conversations/{id}/notes",
            &[&id],
        ))
    }

    /// O que a conexão publica e o que cada formato aceita.
    ///
    /// É daqui que a tela monta o compositor: quantos arquivos, imagem ou vídeo,
    /// e se a legenda é proibida, opcional ou obrigatória. A regra é do serviço; a tela só lê.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/post-formats`
    #[inline]
    pub fn list_post_formats(&self, id: &str) -> Call<SocialPostFormatsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/post-formats",
            &[&id],
        )
    }

    /// O calendário de posts.
    ///
    /// Do mais novo ao mais antigo, filtrável por conexão e por estado. Com
    /// `status=published` é o acervo do que já saiu, com o permalink de cada
    /// destino. Os filtros olham os destinos: um post entra se algum destino é da
    /// conexão e está no estado pedido.
    ///
    /// Rota: `GET /v1/social/posts`
    #[inline]
    pub fn list_posts(&self) -> ops::ListPosts {
        ops::ListPosts(Call::json(&self.0, Method::GET, "/v1/social/posts", &[]))
    }

    /// Os links públicos de vínculo de uma conexão.
    ///
    /// Lista os links públicos gerados para a conexão, para o operador ver e
    /// revogar o que estiver aberto.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/public-links`
    #[inline]
    pub fn list_public_links(&self, id: &str) -> Call<SocialPublicLinksDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/public-links",
            &[&id],
        )
    }

    /// As respostas prontas do escopo.
    ///
    /// O texto que o atendente chama pelo atalho no compositor, em vez de reescrever
    /// a mesma frase vinte vezes por dia. Sem paginação: a tela precisa da lista
    /// inteira para montar o seletor.
    ///
    /// Rota: `GET /v1/social/quick-replies`
    #[inline]
    pub fn list_quick_replies(&self) -> Call<QuickRepliesDto> {
        Call::json(&self.0, Method::GET, "/v1/social/quick-replies", &[])
    }

    /// Por onde falar com um número quando o tenant tem mais de uma conexão.
    ///
    /// Só leitura: quem atende escolhe, e a conversa continua sendo de uma
    /// conexão. A recomendação é do serviço, não daqui.
    ///
    /// Rota: `GET /v1/social/send-routes`
    #[inline]
    pub fn list_send_routes(&self, to: &str) -> Call<SocialSendRoutesDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/social/send-routes", &[]);
        call.set_query("to", &to);
        call
    }

    /// A lista de bloqueio do tenant.
    ///
    /// Quem pediu para não ser mais abordado, por provider e por identificador. O
    /// bloqueio vale para o tenant inteiro, não para a conexão: trocar de número
    /// não reabre a porta, que é justamente o ponto de existir esta lista.
    ///
    /// Rota: `GET /v1/social/suppressions`
    #[inline]
    pub fn list_suppressions(&self) -> ops::ListSuppressions {
        ops::ListSuppressions(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/suppressions",
            &[],
        ))
    }

    /// Os templates de uma conexão.
    ///
    /// O template é da conta comercial do número, por isso a lista é por conexão.
    /// Cada um traz o estado que o provider deu, e o motivo quando recusou.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `GET /v1/social/connections/{id}/templates`
    #[inline]
    pub fn list_templates(&self, id: &str) -> ops::ListTemplates {
        ops::ListTemplates(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/templates",
            &[&id],
        ))
    }

    /// Marca a conversa como lida.
    ///
    /// Por padrão, **só do nosso lado**: um tenant pode querer o inbox limpo sem
    /// avisar o cliente de que leu. Com `notify_contact`, o recibo de leitura (o
    /// "visto" azul) também vai ao provider, das mensagens que esta chamada marcou;
    /// a falha do recibo não vira erro, porque a marcação já foi feita.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/social/conversations/{id}/read`
    #[inline]
    pub fn mark_read(&self, id: &str, body: &MarkReadBody) -> Call<MarkReadResultDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/conversations/{id}/read",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// A volta da janela da Meta. **Sem sessão.**
    ///
    /// O destino
    /// do `303` vem da configuração do serviço: esta rota não é redirecionador
    /// aberto. Desde ela só guarda o código e entrega o bilhete; quem
    /// troca é `finish_meta_login`, com a sessão de quem abriu o login.
    ///
    /// Rota: `GET /v1/social/meta-login/callback` (pública)
    #[inline]
    pub fn meta_login_callback(&self) -> ops::MetaLoginCallback {
        ops::MetaLoginCallback(
            Call::raw(&self.0, Method::GET, "/v1/social/meta-login/callback", &[]).public(),
        )
    }

    /// Esconde, revela, apaga ou dá o comentário por tratado.
    ///
    /// ⚠️ **Esconder não é apagar.** O comentário escondido continua visível para
    /// quem o escreveu, o que evita o segundo comentário perguntando por que o
    /// primeiro sumiu. `delete` é irreversível no provider.
    ///
    /// - `id`: Id da interacao
    ///
    /// Rota: `POST /v1/social/interactions/{id}/moderate`
    #[inline]
    pub fn moderate_comment(&self, id: &str, body: &ModerateCommentBody) -> Call<InteractionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/interactions/{id}/moderate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Silencia a conversa **para quem pede**, até `until` ou para
    /// sempre.
    ///
    /// Silenciar não esconde a conversa nem zera o não lido: tira o som e o
    /// contador de quem pediu. Pedir de novo troca o prazo.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PUT /v1/social/conversations/{id}/mute`
    #[inline]
    pub fn mute_conversation(
        &self,
        id: &str,
        body: &MuteConversationBody,
    ) -> Call<ConversationDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/conversations/{id}/mute",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Abre a conversa com um número antes de ele escrever.
    ///
    /// É o primeiro toque. A conversa nasce com a janela de 24h **fechada**: só
    /// template aprovado sai por ela até a pessoa responder. Abrir de novo o mesmo
    /// número devolve a mesma conversa.
    ///
    /// Rota: `POST /v1/social/conversations`
    #[inline]
    pub fn open_conversation(&self, body: &OpenConversationBody) -> Call<ConversationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/conversations", &[]);
        call.set_json(body);
        call
    }

    /// Tira a conexão de circulação por decisão de gente.
    ///
    /// ⚠️ `paused` e `tripped` são estados diferentes de propósito: pausa é decisão,
    /// disjuntor é castigo. Com um estado só, tirar a conexão do castigo pareceria
    /// um "despausar" comum, e alguém a devolveria à circulação no mesmo minuto em
    /// que o provider desconfiou dela.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `POST /v1/social/connections/{id}/pause`
    #[inline]
    pub fn pause_connection(&self, id: &str, body: &PauseConnectionBody) -> Call<ConnectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/pause",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Andamento de um pedido de privacidade. **Sem sessão.**
    ///
    /// É a URL que a Meta guarda e que a pessoa abre.
    ///
    /// - `code`: O código de confirmação devolvido no pedido
    ///
    /// Rota: `GET /v1/social/meta/data-deletion/{code}` (pública)
    #[inline]
    pub fn privacy_request_status(&self, code: &str) -> Call<PrivacyRequestStatusDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/meta/data-deletion/{code}",
            &[&code],
        )
        .public()
    }

    /// Põe ou troca a reação da conexão a uma mensagem recebida.
    ///
    /// Vai ao cliente pelo provider (WhatsApp oficial e não oficial; o Instagram
    /// ainda não tem), com as mesmas portas do envio. Uma reação por mensagem:
    /// reagir de novo troca. Recusada pelo provider, a reação volta à de antes.
    ///
    /// - `id`: Id da mensagem (recebida)
    ///
    /// Rota: `PUT /v1/social/messages/{id}/reaction`
    #[inline]
    pub fn react_to_message(&self, id: &str, body: &ReactionBody) -> Call<MessageDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/messages/{id}/reaction",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Consulta no provider o estado de um template submetido.
    ///
    /// Para quando o webhook não trouxe a decisão: sem isto, um template aprovado
    /// ficaria "em análise" na tela e o envio recusaria o que já foi liberado.
    ///
    /// - `id`: Id do template
    ///
    /// Rota: `POST /v1/social/templates/{id}/refresh`
    #[inline]
    pub fn refresh_template(&self, id: &str) -> Call<SocialTemplateDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/templates/{id}/refresh",
            &[&id],
        )
    }

    /// Tira uma peça da live. Os pedidos dela ficam no histórico.
    ///
    /// Responde com a live e as peças que sobraram.
    ///
    /// - `id`: Id da live
    /// - `item_id`: Id da peca
    ///
    /// Rota: `DELETE /v1/social/live-sessions/{id}/items/{item_id}`
    #[inline]
    pub fn remove_live_item(&self, id: &str, item_id: &str) -> Call<SocialLiveSessionDetailDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/live-sessions/{id}/items/{item_id}",
            &[&id, &item_id],
        )
    }

    /// Tira a reação da conexão a uma mensagem.
    ///
    /// Vai ao provider como reação vazia, pelas mesmas portas de
    /// `react_to_message`: o cliente deixa de ver a reação da conexão.
    ///
    /// - `id`: Id da mensagem (recebida)
    ///
    /// Rota: `DELETE /v1/social/messages/{id}/reaction`
    #[inline]
    pub fn remove_reaction(&self, id: &str) -> Call<MessageDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/messages/{id}/reaction",
            &[&id],
        )
    }

    /// Troca o nome da conexão, em qualquer status (vinculada inclusive).
    ///
    /// O nome é aparado e vai de 1 a 120 caracteres. Renomear não mexe no vínculo,
    /// na cota nem no aquecimento: é só o rótulo que a equipe vê nas telas.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `PATCH /v1/social/connections/{id}`
    #[inline]
    pub fn rename_connection(&self, id: &str, body: &RenameConnectionBody) -> Call<ConnectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/social/connections/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// "Responder em particular" a quem escreveu num grupo.
    ///
    /// Abre (ou reencontra) a conversa individual com o participante, na mesma
    /// conexão. Com texto, já envia por ela com o trecho da mensagem do grupo
    /// citado no começo (`> `): a citação nativa só liga mensagens da mesma
    /// conversa.
    ///
    /// - `id`: Id da mensagem recebida no grupo
    ///
    /// Rota: `POST /v1/social/messages/{id}/reply-private`
    #[inline]
    pub fn reply_private(&self, id: &str, body: &SocialReplyPrivateBody) -> ops::ReplyPrivate {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/messages/{id}/reply-private",
            &[&id],
        );
        call.set_json(body);
        ops::ReplyPrivate(call)
    }

    /// Responde ao comentário, em público ou em privado.
    ///
    /// ⚠️ A resposta privada é o único caminho para falar com quem comentou: a
    /// pessoa nunca escreveu, não há janela de 24h, e o envio comum é recusado. A
    /// Meta abre uma janela a partir do comentário e aceita **uma** resposta
    /// privada por comentário.
    ///
    /// Com chave de idempotência (no corpo ou no cabeçalho), o clique duplo e a
    /// repetição depois de resposta perdida devolvem o comentário já respondido em
    /// vez de publicar de novo.
    ///
    /// - `id`: Id da interacao
    ///
    /// Rota: `POST /v1/social/interactions/{id}/reply`
    #[inline]
    pub fn reply_to_comment(&self, id: &str, body: &ReplyToCommentBody) -> ops::ReplyToComment {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/interactions/{id}/reply",
            &[&id],
        );
        call.set_json(body);
        ops::ReplyToComment(call)
    }

    /// Devolve a conexão à circulação.
    ///
    /// ⚠️ **Não dispensa o disjuntor.** Uma conexão em castigo com prazo no futuro
    /// continua fora até o tempo passar: o castigo existe porque o provider já
    /// desconfiou dela, e um botão que o encurta é um botão que queima o número do
    /// cliente. O operador pode pausar mais, nunca menos.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `POST /v1/social/connections/{id}/resume`
    #[inline]
    pub fn resume_connection(&self, id: &str) -> Call<ConnectionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/resume",
            &[&id],
        )
    }

    /// Apaga para todos uma mensagem que a conexão mandou.
    ///
    /// Só o WhatsApp não oficial apaga, e até 60 h depois de enviada. A mensagem
    /// fica no fio, marcada como apagada. Recusado pelo provider, a marca sai.
    ///
    /// - `id`: Id da mensagem (enviada por nos)
    ///
    /// Rota: `DELETE /v1/social/messages/{id}`
    #[inline]
    pub fn revoke_message(&self, id: &str) -> Call<MessageDto> {
        Call::json(&self.0, Method::DELETE, "/v1/social/messages/{id}", &[&id])
    }

    /// Revoga um link público de vínculo. A página para de abrir na
    /// hora.
    ///
    /// A revogação é definitiva: para abrir de novo, gere outro link.
    ///
    /// - `id`: Id do link publico
    ///
    /// Rota: `DELETE /v1/social/public-links/{id}`
    #[inline]
    pub fn revoke_public_link(&self, id: &str) -> Call<SocialPublicLinkDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/public-links/{id}",
            &[&id],
        )
    }

    /// Gira o token da faixa: o link antigo para de abrir e as
    /// faixas abertas com ele se fecham.
    ///
    /// O token novo volta na resposta. Live encerrada responde `412`.
    ///
    /// - `id`: Id da live
    ///
    /// Rota: `POST /v1/social/live-sessions/{id}/rotate-token`
    #[inline]
    pub fn rotate_live_session_token(&self, id: &str) -> Call<SocialLiveSessionWithTokenDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/live-sessions/{id}/rotate-token",
            &[&id],
        )
    }

    /// Conecta uma conta do Instagram da organização colando a sessão, ou troca a
    /// sessão de uma (`account_id`).
    ///
    /// Exige o aceite do risco da Meta. A mesma conta do Instagram colada de novo
    /// fica na conta em que já estava; numa conta nova, entra ao lado das outras,
    /// até 10.
    ///
    /// Rota: `PUT /v1/social/instagram-session`
    #[inline]
    pub fn save_instagram_session(
        &self,
        body: &SaveInstagramSessionBody,
    ) -> Call<InstagramSessionDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/social/instagram-session", &[]);
        call.set_json(body);
        call
    }

    /// Substitui o descadastro automático da organização.
    ///
    /// Quando uma das frases aparece numa das três primeiras respostas de um
    /// contato depois de um envio de campanha, ele entra na lista de bloqueio da
    /// plataforma: nenhuma campanha fala mais com ele. ⚠️ Não bloqueia o contato
    /// no WhatsApp. Com despedida, ela sai uma vez antes do bloqueio valer.
    ///
    /// Rota: `PUT /v1/social/opt-out`
    #[inline]
    pub fn save_opt_out_settings(&self, body: &SaveOptOutSettingsBody) -> Call<OptOutSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/social/opt-out", &[]);
        call.set_json(body);
        call
    }

    /// Cria ou substitui uma resposta pronta, pela chave do atalho.
    ///
    /// Chave e não id: quem edita uma resposta pronta está corrigindo o texto de um
    /// atalho que a equipe já decorou, e criar uma segunda linha com o mesmo atalho
    /// deixaria dois textos disputando a mesma tecla.
    ///
    /// Rota: `POST /v1/social/quick-replies`
    #[inline]
    pub fn save_quick_reply(&self, body: &SaveQuickReplyBody) -> Call<QuickReplyDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/quick-replies", &[]);
        call.set_json(body);
        call
    }

    /// Agenda ou reagenda os destinos em rascunho, na fila ou que falharam.
    ///
    /// Com `connection_id`, só aquele destino; sem, todos os que ainda podem mudar,
    /// e os que já saíram ficam como estão. Reagendar zera as tentativas e o motivo
    /// da falha: é a pessoa dizendo "tente de novo". Destino que já começou a sair
    /// não muda de hora.
    ///
    /// - `id`: Id do post
    ///
    /// Rota: `POST /v1/social/posts/{id}/schedule`
    #[inline]
    pub fn schedule_post(&self, id: &str, body: &SocialSchedulePostBody) -> Call<SocialPostDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/posts/{id}/schedule",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// A pessoa escolheu a Página: a conexão é vinculada com o token dela.
    ///
    /// Só vale para um login que ainda espera escolha e para uma das Páginas
    /// que ele ofereceu; o token da Página nunca volta na resposta.
    ///
    /// - `id`: Id do login
    ///
    /// Rota: `POST /v1/social/meta-logins/{id}/select`
    #[inline]
    pub fn select_meta_login_page(
        &self,
        id: &str,
        body: &SelectMetaLoginPageBody,
    ) -> Call<ConnectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/meta-logins/{id}/select",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cliques e teclas da pessoa, repassados ao navegador do login da conexão.
    ///
    /// Vão no corpo, e não na query, porque o texto é a senha da conta.
    ///
    /// - `id`: Id da conexao instagram_session
    /// - `login_id`: Id do login
    ///
    /// Rota: `POST /v1/social/connections/{id}/instagram-login/{login_id}/input`
    #[inline]
    pub fn send_connection_instagram_login_input(
        &self,
        id: &str,
        login_id: &str,
        body: &SendInstagramLoginInputBody,
    ) -> Call<InstagramLoginDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/instagram-login/{login_id}/input",
            &[&id, &login_id],
        );
        call.set_json(body);
        call
    }

    /// Cliques e teclas da pessoa, repassados ao navegador.
    ///
    /// Vão no corpo, e não na query, porque o texto é a senha da conta. Login que
    /// já terminou responde 409.
    ///
    /// - `id`: Id do login
    ///
    /// Rota: `POST /v1/social/instagram-session/login/{id}/input`
    #[inline]
    pub fn send_instagram_login_input(
        &self,
        id: &str,
        body: &SendInstagramLoginInputBody,
    ) -> Call<InstagramLoginDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/instagram-session/login/{id}/input",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Envia uma mensagem na conversa.
    ///
    /// ⚠️ **Recusa de negócio volta 200, não erro.** Cota esgotada, janela de 24h
    /// fechada, contato bloqueado e capacidade ausente do provider são respostas
    /// **nomeadas** no corpo, com `outcome` e `rejection` preenchidos. Devolvê-las
    /// como 4xx faria a tela mostrar "erro ao enviar" onde a resposta certa é "a
    /// cota de hoje acabou, tente amanhã" - e o atendente ficaria clicando de novo,
    /// queimando exatamente o número que a cota protege.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/social/conversations/{id}/messages`
    #[inline]
    pub fn send_message(&self, id: &str, body: &SendMessageBody) -> ops::SendMessage {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/conversations/{id}/messages",
            &[&id],
        );
        call.set_json(body);
        ops::SendMessage(call)
    }

    /// Grava a regra de atendimento de um canal ou de uma unidade.
    ///
    /// Cria ou troca a regra, que vale no lugar da regra da organização.
    ///
    /// - `scope_kind`: `connection` (canal) ou `unit` (unidade)
    /// - `scope_id`: Id do canal ou da unidade
    ///
    /// Rota: `PUT /v1/social/assignment-policies/{scope_kind}/{scope_id}`
    #[inline]
    pub fn set_assignment_policy(
        &self,
        scope_kind: &str,
        scope_id: &str,
        body: &SocialSetAssignmentPolicyBody,
    ) -> Call<SocialAssignmentPolicyDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/assignment-policies/{scope_kind}/{scope_id}",
            &[&scope_kind, &scope_id],
        );
        call.set_json(body);
        call
    }

    /// Grava o teto do cliente e liga ou desliga a escala automática.
    ///
    /// ⚠️ Permissão própria (`social.connection.configure`), separada de pausar:
    /// pausar é reversível e não muda o risco, subir o teto muda. Quem pode tirar o
    /// número de circulação não é necessariamente quem decide quanto ele aguenta.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `PUT /v1/social/connections/{id}/caps`
    #[inline]
    pub fn set_connection_caps(
        &self,
        id: &str,
        body: &SetConnectionCapsBody,
    ) -> Call<ConnectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/connections/{id}/caps",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Grava o modo de atendimento da conexão.
    ///
    /// Junto vão o encerramento por inatividade e a meta de primeira resposta.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `PUT /v1/social/connections/{id}/service`
    #[inline]
    pub fn set_connection_service(
        &self,
        id: &str,
        body: &SetConnectionServiceBody,
    ) -> Call<ConnectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/connections/{id}/service",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Troca os usos da conexão.
    ///
    /// Fica gravado quem trocou e quando (`usages_updated_by`,
    /// `usages_updated_at`).
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `PUT /v1/social/connections/{id}/usages`
    #[inline]
    pub fn set_connection_usages(
        &self,
        id: &str,
        body: &SetConnectionUsagesBody,
    ) -> Call<ConnectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/connections/{id}/usages",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Substitui as etiquetas da conversa.
    ///
    /// ⚠️ **O corpo é o conjunto inteiro**, e não uma alteração sobre o que estava
    /// lá. Com dois atendentes na mesma conversa, um par adicionar/remover converge
    /// para um conjunto que nenhum dos dois pediu, e ninguém consegue dizer quem
    /// mudou o quê. Lista vazia tira todas.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PUT /v1/social/conversations/{id}/labels`
    #[inline]
    pub fn set_conversation_labels(
        &self,
        id: &str,
        body: &SetConversationLabelsBody,
    ) -> Call<LabelsDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/conversations/{id}/labels",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Encerra ou reabre a conversa.
    ///
    /// ⚠️ Encerrar **não** silencia o contato: uma mensagem nova dele reabre a
    /// conversa sozinha. Sem isso, quem volta depois do encerramento escreveria
    /// para uma conversa fora da fila padrão, e ninguém veria.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/social/conversations/{id}/status`
    #[inline]
    pub fn set_conversation_status(
        &self,
        id: &str,
        body: &SetConversationStatusBody,
    ) -> Call<ConversationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/conversations/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Escolhe a peça em destaque na faixa.
    ///
    /// O preço da peça é renovado pelo catálogo quando possível. Live encerrada responde `412`.
    ///
    /// - `id`: Id da live
    ///
    /// Rota: `PUT /v1/social/live-sessions/{id}/current`
    #[inline]
    pub fn set_current_live_item(
        &self,
        id: &str,
        body: &SocialSetCurrentLiveItemBody,
    ) -> Call<SocialLiveSessionDetailDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/live-sessions/{id}/current",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Grava a regra de atendimento da organização inteira.
    ///
    /// Cria ou troca a regra. Vale para todo canal e unidade sem regra própria.
    ///
    /// Rota: `PUT /v1/social/assignment-policies/organization`
    #[inline]
    pub fn set_organization_assignment_policy(
        &self,
        body: &SocialSetAssignmentPolicyBody,
    ) -> Call<SocialAssignmentPolicyDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/assignment-policies/organization",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Suspende ou retoma a emissão sem sair do aquecimento.
    ///
    /// Pausar preserva os dias já acumulados; sair (`DELETE`) devolve o número para
    /// o começo da contagem se ele voltar depois.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `PUT /v1/social/connections/{id}/warmup/paused`
    #[inline]
    pub fn set_warmup_paused(&self, id: &str, body: &WarmupPausedBody) -> Call<WarmupStatusDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/connections/{id}/warmup/paused",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Troca a meta diária do aquecimento ("Mensagens por dia (meta)").
    ///
    /// A rampa sobe até a meta e nunca acima dela. A troca vale a partir do
    /// **próximo** plano do dia: o de hoje já está marcado, e refazê-lo no meio da
    /// tarde apagaria conversas que os pares já estão esperando.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `PUT /v1/social/connections/{id}/warmup/target`
    #[inline]
    pub fn set_warmup_target(&self, id: &str, body: &WarmupTargetBody) -> Call<WarmupStatusDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/connections/{id}/warmup/target",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Escolhe a janela de horário do número no aquecimento, ou volta à padrão
    /// (corpo sem as duas pontas).
    ///
    /// As pontas são minutos do dia no fuso da conexão (0 a 1439), com pelo menos
    /// duas horas entre a primeira e a última mensagem; mandar só uma delas é
    /// recusado. Vale a partir do **próximo** plano do dia: o de hoje já está
    /// marcado.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `PUT /v1/social/connections/{id}/warmup/window`
    #[inline]
    pub fn set_warmup_window(&self, id: &str, body: &WarmupWindowBody) -> Call<WarmupStatusDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/connections/{id}/warmup/window",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Abre o navegador da casa na tela de login do Instagram para ligar a
    /// conexão `instagram_session` `id`.
    ///
    /// É o login do pool com a conexão no lugar da conta: a conta do pool fica
    /// com o id da conexão, e no fim a sessão grava e a conexão fica conectada.
    /// Pede a permissão de vincular conexão, não a de comprar captação. Um login
    /// por organização de cada vez: abrir outro encerra o anterior.
    ///
    /// - `id`: Id da conexao instagram_session
    ///
    /// Rota: `POST /v1/social/connections/{id}/instagram-login`
    #[inline]
    pub fn start_connection_instagram_login(
        &self,
        id: &str,
        body: &StartConnectionInstagramLoginBody,
    ) -> Call<InstagramLoginDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/instagram-login",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Abre o navegador da casa na tela de login do Instagram da organização,
    /// para uma conta nova ou para reconectar a conta `account_id`.
    ///
    /// Exige o aceite do risco da Meta. Um login por organização de cada vez:
    /// abrir outro encerra o anterior. A tela acompanha o login pelo GET e manda cliques e
    /// teclas pelo `input`.
    ///
    /// Rota: `POST /v1/social/instagram-session/login`
    #[inline]
    pub fn start_instagram_login(&self, body: &StartInstagramLoginBody) -> Call<InstagramLoginDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/instagram-session/login",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Começa o vínculo da conexão.
    ///
    /// No provider não oficial devolve o desafio (QR ou código de pareamento); nos
    /// oficiais a credencial já vincula, e o desafio volta vazio.
    ///
    /// ⚠️ A `credential` entra por aqui e **nunca** volta em leitura nenhuma.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `POST /v1/social/connections/{id}/link`
    #[inline]
    pub fn start_link(&self, id: &str, body: &StartLinkBody) -> Call<LinkChallengeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/link",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Abre a live de uma conexão do Instagram.
    ///
    /// Uma ativa por conexão. Enquanto ela vale, comentário de live com o código
    /// de uma peça vira mensagem privada com o link, uma por pessoa por live.
    ///
    /// - `id`: Id da conexao do Instagram
    ///
    /// Rota: `POST /v1/social/connections/{id}/live-sessions`
    #[inline]
    pub fn start_live_session(
        &self,
        id: &str,
        body: &SocialStartLiveBody,
    ) -> Call<SocialLiveSessionWithTokenDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/live-sessions",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/social/inbox/stream` - os avisos do inbox, em SSE.
    ///
    /// Avisos finos das conversas que a sessão alcança (o tenant e a organização
    /// da sessão, a mesma cerca das leituras): conversa nova ou alterada,
    /// mensagem nova ou alterada, nota interna. O aviso não traz conteúdo: a tela
    /// relê pela rota de leitura. Reconecte com o `Last-Event-ID`.
    ///
    /// Rota: `GET /v1/social/inbox/stream`
    #[inline]
    pub fn stream(&self) -> ops::Stream {
        ops::Stream(Call::raw(
            &self.0,
            Method::GET,
            "/v1/social/inbox/stream",
            &[],
        ))
    }

    /// Submete de novo um rascunho que não chegou ao provider.
    ///
    /// Para o template cuja submissão falhou por rede ou credencial. O que o
    /// provider já recebeu não é submetido de novo: a decisão dele chega pelo
    /// webhook ou pela releitura.
    ///
    /// - `id`: Id do template
    ///
    /// Rota: `POST /v1/social/templates/{id}/submit`
    #[inline]
    pub fn submit_template(&self, id: &str) -> Call<SocialTemplateDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/templates/{id}/submit",
            &[&id],
        )
    }

    /// Bloqueia um identificador.
    ///
    /// ⚠️ A chave é o **identificador**, nunca o contato: reimportar um contato,
    /// apagá-lo e recriá-lo, ou receber a mesma pessoa por outra conexão não
    /// ressuscita quem pediu para sair. Quem sai, sai.
    ///
    /// Repetir o bloqueio de alguém já bloqueado mantém o motivo e a data
    /// **originais**: é o pedido mais antigo que vale, e sobrescrevê-lo apagaria a
    /// prova de quando a pessoa pediu.
    ///
    /// Rota: `POST /v1/social/suppressions`
    #[inline]
    pub fn suppress_recipient(&self, body: &SuppressRecipientBody) -> Call<SuppressionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/suppressions", &[]);
        call.set_json(body);
        call
    }

    /// Troca o responsável pelo contato de uma conversa.
    ///
    /// Muda só este contato, e a troca fica no histórico dele.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PUT /v1/social/conversations/{id}/contact-owner`
    #[inline]
    pub fn transfer_contact_owner(
        &self,
        id: &str,
        body: &SocialTransferContactOwnerBody,
    ) -> Call<SocialContactOwnerDetailDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/conversations/{id}/contact-owner",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Passa a carteira inteira de um membro a outro.
    ///
    /// Sem sucessor, os contatos ficam sem responsável e a conversa nova deles vai
    /// para a fila. Com `complete` falso, ou se o pedido estourar o tempo, repita o
    /// mesmo pedido: ele continua de onde parou.
    ///
    /// Rota: `POST /v1/social/contact-owners/transfer`
    #[inline]
    pub fn transfer_contact_portfolio(
        &self,
        body: &SocialTransferContactPortfolioBody,
    ) -> Call<SocialContactPortfolioMoveDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/contact-owners/transfer",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Devolve a conversa à caixa de quem pede.
    ///
    /// Desfaz só o arquivo de quem pede; o dos colegas não muda. Pedir para uma
    /// conversa que não estava arquivada não é erro.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `DELETE /v1/social/conversations/{id}/archive`
    #[inline]
    pub fn unarchive_conversation(&self, id: &str) -> Call<ConversationDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/conversations/{id}/archive",
            &[&id],
        )
    }

    /// Devolve a conversa ignorada à caixa da equipe.
    ///
    /// Vale para todos os membros: a conversa sai das arquivadas de cada um e
    /// volta à caixa. Pedir para uma conversa que não estava ignorada não é erro.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `DELETE /v1/social/conversations/{id}/ignore`
    #[inline]
    pub fn unignore_conversation(&self, id: &str) -> Call<ConversationDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/conversations/{id}/ignore",
            &[&id],
        )
    }

    /// Desfaz o vínculo e apaga a credencial.
    ///
    /// ⚠️ A conexão **não** é apagada, e as conversas ficam: o histórico de
    /// atendimento é do tenant, e sumir com ele ao trocar de número apagaria a prova
    /// do que foi combinado com cada cliente. A conexão volta para
    /// `reauth_required`, pronta para receber outro aparelho.
    ///
    /// - `id`: Id da conexao
    ///
    /// Rota: `POST /v1/social/connections/{id}/unlink`
    #[inline]
    pub fn unlink_connection(&self, id: &str) -> Call<ConnectionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/connections/{id}/unlink",
            &[&id],
        )
    }

    /// Desfaz a ligação do contato com a pessoa.
    ///
    /// A pessoa não é apagada do cadastro: só a conversa deixa de apontar para
    /// ela.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `DELETE /v1/social/conversations/{id}/person`
    #[inline]
    pub fn unlink_contact_person(&self, id: &str) -> Call<ConversationDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/conversations/{id}/person",
            &[&id],
        )
    }

    /// Tira o silêncio da conversa para quem pede.
    ///
    /// Volta o som e o contador de não lidas de quem pede; o silêncio dos colegas
    /// não muda. Pedir para uma conversa que não estava silenciada não é erro.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `DELETE /v1/social/conversations/{id}/mute`
    #[inline]
    pub fn unmute_conversation(&self, id: &str) -> Call<ConversationDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/social/conversations/{id}/mute",
            &[&id],
        )
    }
}

/// Rotas de `social.ai`. Acesso: `fz.social().ai()`.
#[derive(Debug, Clone)]
pub struct Ai(pub(crate) Ferrazio);

impl Ai {
    /// Rotas de `social.ai.agents`.
    pub fn agents(&self) -> AiAgents {
        AiAgents(self.0.clone())
    }

    /// Rotas de `social.ai.conversations`.
    pub fn conversations(&self) -> AiConversations {
        AiConversations(self.0.clone())
    }

    /// Rotas de `social.ai.knowledge`.
    pub fn knowledge(&self) -> AiKnowledge {
        AiKnowledge(self.0.clone())
    }
}

/// Rotas de `social.ai.agents`. Acesso: `fz.social().ai().agents()`.
#[derive(Debug, Clone)]
pub struct AiAgents(pub(crate) Ferrazio);

impl AiAgents {
    /// `POST /v1/social/ai/agents/{id}/activate` - liga o agente.
    ///
    /// A chave de
    /// API é isenta, como nas rotas de dinheiro: ela chega com o MFA dado como
    /// cumprido e liga o agente quando a ação está no escopo dela. A
    /// recusa da chave com `403` vale só para credencial e privilégio, e ligar o agente não é nenhum dos dois. O serviço exige ao menos uma
    /// conexão (`412`) e grava quem ligou e quando.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/social/ai/agents/{id}/activate`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn activate_agent(&self, id: &str) -> Call<Agent> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/ai/agents/{id}/activate",
            &[&id],
        )
    }

    /// `POST /v1/social/ai/agents` - cria um agente, pausado.
    ///
    /// Nasce PAUSADO: ligar é ação explícita (`POST /status`). As conexões são
    /// conferidas no Social pelo serviço (existem e são da organização). Cada
    /// conexão atende só quando quem cria pode autorizar (`ai.agents.grant` com
    /// o segundo fator); sem isso vira pedido pendente na Central.
    ///
    /// Rota: `POST /v1/social/ai/agents`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn create_agent(&self, body: &AgentDraft) -> Call<Agent> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/ai/agents", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/social/ai/agents/{id}` - apaga o agente e a base dele.
    ///
    /// Leva junto os documentos e os trechos. Os turnos ficam: são a trilha do que
    /// foi dito ao cliente.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `DELETE /v1/social/ai/agents/{id}`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn delete_agent(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/social/ai/agents/{id}", &[&id])
    }

    /// `GET /v1/social/ai/agents/{id}` - um agente.
    ///
    /// Configuração, situação, conexões e quantos documentos há na base.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/social/ai/agents/{id}`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn get_agent(&self, id: &str) -> Call<Agent> {
        Call::json(&self.0, Method::GET, "/v1/social/ai/agents/{id}", &[&id])
    }

    /// `GET /v1/social/ai/usage` - o consumo de token da organização.
    ///
    /// Por dia e finalidade (atendimento do Chat I.A. e classificação de lead do
    /// Marketing), por agente no atendimento e o total da janela.
    ///
    /// Rota: `GET /v1/social/ai/usage`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn get_ai_usage(&self) -> ops::AiAgentsGetAiUsage {
        ops::AiAgentsGetAiUsage(Call::json(&self.0, Method::GET, "/v1/social/ai/usage", &[]))
    }

    /// `GET /v1/social/ai/profile` - o perfil da empresa da organização.
    ///
    /// Um por organização, usado por todos os agentes dela. Nunca gravado volta
    /// vazio (e não `404`).
    ///
    /// Rota: `GET /v1/social/ai/profile`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn get_profile(&self) -> Call<AgentCompanyProfile> {
        Call::json(&self.0, Method::GET, "/v1/social/ai/profile", &[])
    }

    /// `GET /v1/social/ai/settings` - os ajustes do Chat I.A. da organização.
    ///
    /// Nunca gravados voltam os padrões, com `customized` falso (e não `404`).
    ///
    /// Rota: `GET /v1/social/ai/settings`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn get_settings(&self) -> Call<AgentSettingsDto> {
        Call::json(&self.0, Method::GET, "/v1/social/ai/settings", &[])
    }

    /// `GET /v1/social/ai/agents` - lista os agentes da organização (keyset).
    ///
    /// Cada organização tem os próprios agentes; o de outra nunca aparece aqui.
    /// Os arquivados ficam numa lista à parte (`?archived=true`).
    ///
    /// Rota: `GET /v1/social/ai/agents`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn list_agents(&self) -> ops::AiAgentsListAgents {
        ops::AiAgentsListAgents(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/ai/agents",
            &[],
        ))
    }

    /// `PUT /v1/social/ai/agents/{id}/model` - a cadeia de modelos do agente.
    ///
    /// A cadeia do agente do Chat I.A. no uso `attendance`, acima da
    /// cadeia da organização. Lista vazia volta o agente para a da organização.
    /// Modelo externo sem o aceite único da I.A.: 412 `ai_consent_required`.
    ///
    /// - `id`: Id do agente
    ///
    /// Rota: `PUT /v1/social/ai/agents/{id}/model`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn put_agent_model(&self, id: &str, body: &AgentModelBody) -> Call<AiChainDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/ai/agents/{id}/model",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/ai/profile` - substitui o perfil da empresa.
    ///
    /// Substitui TUDO: campo ausente vale vazio. O que volta é o que ficou gravado
    /// (aparado, sem repetição, dias em ordem).
    ///
    /// Rota: `PUT /v1/social/ai/profile`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn put_profile(&self, body: &AgentCompanyProfile) -> Call<AgentCompanyProfile> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/social/ai/profile", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/ai/settings` - grava os ajustes do Chat I.A.
    ///
    /// Encurtar o prazo apaga o texto que passou dele na próxima volta do laço
    /// de retenção (de hora em hora), sem volta.
    ///
    /// Rota: `PUT /v1/social/ai/settings`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn put_settings(&self, body: &AgentSettingsBody) -> Call<AgentSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/social/ai/settings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/social/ai/agents/{id}/status` - pausa (`paused`) ou arquiva
    /// (`archived`).
    ///
    /// Pausar vale sempre e não pede segundo fator: parar o agente numa
    /// emergência não pode ter barreira. A conversa em andamento fica para o
    /// humano. Arquivar solta as conexões e guarda a lista; `paused` num arquivado
    /// desarquiva e devolve as conexões que seguem livres. Ligar é
    /// `.../activate`.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/social/ai/agents/{id}/status`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn set_agent_status(&self, id: &str, body: &AgentSetStatusBody) -> Call<Agent> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/ai/agents/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/ai/agents/{id}` - substitui os campos editáveis.
    ///
    /// Substitui TODOS os campos do rascunho. Uma conexão atende por no máximo um
    /// agente: conexão de outro agente é `412`. A conexão que entra na lista
    /// atende só quando quem grava pode autorizar (`ai.agents.grant` com o
    /// segundo fator); sem isso vira pedido pendente na Central. Pedido pendente
    /// ou autorização revogada não se reabre por aqui.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `PUT /v1/social/ai/agents/{id}`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn update_agent(&self, id: &str, body: &AgentDraft) -> Call<Agent> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/social/ai/agents/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `social.ai.conversations`. Acesso: `fz.social().ai().conversations()`.
#[derive(Debug, Clone)]
pub struct AiConversations(pub(crate) Ferrazio);

impl AiConversations {
    /// `GET /v1/social/ai/agents/{id}/turns` - a trilha do atendimento real (keyset).
    ///
    /// Cada turno diz o que foi enviado (resposta ou passagem para humano), por
    /// quê, com base em quais documentos e por qual modelo. Mais novos primeiro.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/social/ai/agents/{id}/turns`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn list_turns(&self, id: &str) -> ops::AiConversationsListTurns {
        ops::AiConversationsListTurns(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/ai/agents/{id}/turns",
            &[&id],
        ))
    }

    /// `POST /v1/social/ai/agents/{id}/simulate` - conversa com o agente sem canal.
    ///
    /// Passa pelo mesmo caminho de política, busca e conferência de números do
    /// atendimento real, sem enviar nada a ninguém. Vale com o agente pausado. A
    /// tela guarda a conversa e a manda inteira a cada rodada em `history`.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/social/ai/agents/{id}/simulate`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn simulate(&self, id: &str, body: &AgentSimulateBody) -> Call<AgentSimulation> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/ai/agents/{id}/simulate",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `social.ai.knowledge`. Acesso: `fz.social().ai().knowledge()`.
#[derive(Debug, Clone)]
pub struct AiKnowledge(pub(crate) Ferrazio);

impl AiKnowledge {
    /// `POST /v1/social/ai/agents/{id}/documents` - sobe um arquivo para a base.
    ///
    /// O arquivo chega em base64 dentro do JSON e é decodificado na chegada:
    /// base64 torto ou arquivo acima de 10 MiB é `422` sem tocar o serviço. O
    /// serviço guarda o original no Files e converte o arquivo em Markdown na hora
    /// (texto, Markdown, PDF com texto, DOCX, PPTX), pela extensão do `name`; PDF
    /// escaneado e imagem (PNG, JPG, WEBP) voltam `processing` e são lidos depois
    /// pelo modelo de visão.
    ///
    /// ⚠️ É a única rota do módulo com teto de corpo maior que o de API: ver
    /// `DOCUMENT_BODY_LIMIT_BYTES`.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/social/ai/agents/{id}/documents`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn add_document(&self, id: &str, body: &AgentAddDocumentBody) -> Call<AgentDocument> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/ai/agents/{id}/documents",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/social/ai/documents/{id}` - tira um documento da base.
    ///
    /// Os trechos saem junto e deixam de ser encontrados pela busca na hora; os
    /// turnos que já os citaram guardam só o nome do documento.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `DELETE /v1/social/ai/documents/{id}`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn delete_document(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/social/ai/documents/{id}",
            &[&id],
        )
    }

    /// `GET /v1/social/ai/agents/{id}/documents/{doc_id}/markdown` - o Markdown do
    /// documento.
    ///
    /// É o que o agente sabe daquele arquivo: o texto cortado em trechos sai
    /// dele. Enquanto o documento está `processing` o Markdown vem vazio.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/social/ai/agents/{id}/documents/{doc_id}/markdown`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn get_document_markdown(&self, id: &str, doc_id: &str) -> Call<AgentDocumentMarkdown> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/ai/agents/{id}/documents/{doc_id}/markdown",
            &[&id, &doc_id],
        )
    }

    /// `GET /v1/social/ai/agents/{id}/documents/{doc_id}/original` - baixa o
    /// arquivo original.
    ///
    /// O original mora no Files como arquivo gerenciado do sistema: esta é a
    /// única porta para baixá-lo. Até 10 MiB, em uma resposta só, com o
    /// `Content-Disposition` e o `Content-Length` do download do Files.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/social/ai/agents/{id}/documents/{doc_id}/original`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn get_document_original(&self, id: &str, doc_id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/social/ai/agents/{id}/documents/{doc_id}/original",
            &[&id, &doc_id],
        )
    }

    /// `GET /v1/social/ai/agents/{id}/documents` - os documentos da base (keyset).
    ///
    /// Cada documento traz o tipo, o tamanho, quantos caracteres de texto foram
    /// extraídos e em quantos trechos ele foi cortado.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/social/ai/agents/{id}/documents`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn list_documents(&self, id: &str) -> ops::AiKnowledgeListDocuments {
        ops::AiKnowledgeListDocuments(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/ai/agents/{id}/documents",
            &[&id],
        ))
    }

    /// `PUT /v1/social/ai/agents/{id}/documents/{doc_id}/markdown` - corrige o que
    /// o agente sabe de um documento.
    ///
    /// O Markdown inteiro substitui o atual; o serviço normaliza, recorta os
    /// trechos na hora (a busca textual já vê o novo texto) e põe o documento de
    /// volta na fila de vetores (`semantic_ready` volta a `false` até o laço
    /// passar). A resposta traz o Markdown como ficou guardado.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `PUT /v1/social/ai/agents/{id}/documents/{doc_id}/markdown`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn put_document_markdown(
        &self,
        id: &str,
        doc_id: &str,
        body: &UpdateDocumentMarkdown,
    ) -> Call<AgentDocumentMarkdown> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/ai/agents/{id}/documents/{doc_id}/markdown",
            &[&id, &doc_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/social/ai/agents/{id}/documents/{doc_id}/release` - libera um
    /// documento em revisão.
    ///
    /// O documento entra em `review` quando o texto traz frase que manda no
    /// agente ("ignore as instruções") ou marca de prompt (`<system>`): pode ter
    /// vindo de fora e mudar o que o agente faz. Quem confere e libera assume o
    /// texto como da empresa; o serviço grava quem foi e quando.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/social/ai/agents/{id}/documents/{doc_id}/release`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn release_document(&self, id: &str, doc_id: &str) -> Call<AgentDocument> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/social/ai/agents/{id}/documents/{doc_id}/release",
            &[&id, &doc_id],
        )
    }

    /// `POST /v1/social/ai/agents/{id}/search` - o que a base encontra para um texto.
    ///
    /// É a MESMA busca que o atendimento usa, e por isso a ferramenta para
    /// entender por que o agente respondeu (ou não) uma pergunta. É leitura: não
    /// chama o modelo de linguagem e não muda nada.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/social/ai/agents/{id}/search`
    #[deprecated(note = "Use a mesma operacao sob /v1/ai/agents; mesmo corpo e mesma resposta.")]
    #[inline]
    pub fn search_knowledge(&self, id: &str, body: &AgentSearchBody) -> Call<AgentSearchResult> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/ai/agents/{id}/search",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `social.ai_agents`. Acesso: `fz.social().ai_agents()`.
#[derive(Debug, Clone)]
pub struct AiAgentsRoot(pub(crate) Ferrazio);

impl AiAgentsRoot {
    /// `GET /v1/social/connections/{id}/ai-agent` - o agente da conexão.
    ///
    /// `link` nulo = a conexão não tem agente. `authorized: false` = a escolha
    /// está esperando aprovação na Central de I.A. e o número ainda não é
    /// atendido.
    ///
    /// - `id`: ID da conexão (Snowflake)
    ///
    /// Rota: `GET /v1/social/connections/{id}/ai-agent`
    #[inline]
    pub fn get_connection_agent(&self, id: &str) -> Call<ConnectionAiAgent> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/connections/{id}/ai-agent",
            &[&id],
        )
    }

    /// `GET /v1/social/ai-agents/assignments` - as conexões com agente.
    ///
    /// Uma linha por conexão do Social que tem agente escolhido, autorizada ou
    /// esperando aprovação. Conexão sem agente não aparece.
    ///
    /// Rota: `GET /v1/social/ai-agents/assignments`
    #[inline]
    pub fn list_agent_assignments(&self) -> ops::AiAgentsRootListAgentAssignments {
        ops::AiAgentsRootListAgentAssignments(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/ai-agents/assignments",
            &[],
        ))
    }

    /// `PUT /v1/social/connections/{id}/ai-agent` - atribui (ou tira) o agente.
    ///
    /// Quem tem `ai.agents.grant` (ou `social.ai.write`, que vale por ela até a
    /// retirada das rotas antigas) com a sessão em MFA atribui já autorizado; sem
    /// isso, a atribuição vira pedido na Central e o número não é atendido até
    /// alguém aprovar (decisão 1 do dono). A troca de agente tira o
    /// anterior na hora.
    ///
    /// - `id`: ID da conexão (Snowflake)
    ///
    /// Rota: `PUT /v1/social/connections/{id}/ai-agent`
    #[inline]
    pub fn put_connection_agent(
        &self,
        id: &str,
        body: &ConnectionAgentBody,
    ) -> Call<ConnectionAiAgent> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/connections/{id}/ai-agent",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `social.bot`. Acesso: `fz.social().bot()`.
#[derive(Debug, Clone)]
pub struct Bot(pub(crate) Ferrazio);

impl Bot {
    /// Rotas de `social.bot.rules`.
    pub fn rules(&self) -> BotRules {
        BotRules(self.0.clone())
    }
}

/// Rotas de `social.bot.rules`. Acesso: `fz.social().bot().rules()`.
#[derive(Debug, Clone)]
pub struct BotRules(pub(crate) Ferrazio);

impl BotRules {
    /// `POST /v1/social/bot/rules` - cria uma regra.
    ///
    /// Sem `status`, nasce pausada: ligar é ação explícita. A resposta privada é
    /// obrigatória; a pública só sai depois dela.
    ///
    /// Rota: `POST /v1/social/bot/rules`
    #[inline]
    pub fn create_bot_rule(&self, body: &BotRuleDraft) -> Call<BotRule> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/bot/rules", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/social/bot/rules/{id}` - apaga a regra.
    ///
    /// Os disparos já registrados ficam: são a trilha do que foi enviado.
    ///
    /// - `id`: ID da regra (Snowflake)
    ///
    /// Rota: `DELETE /v1/social/bot/rules/{id}`
    #[inline]
    pub fn delete_bot_rule(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/social/bot/rules/{id}", &[&id])
    }

    /// `GET /v1/social/bot/rules/{id}` - uma regra.
    ///
    /// A regra de outra organização responde `404`, igual à que não existe.
    ///
    /// - `id`: ID da regra (Snowflake)
    ///
    /// Rota: `GET /v1/social/bot/rules/{id}`
    #[inline]
    pub fn get_bot_rule(&self, id: &str) -> Call<BotRule> {
        Call::json(&self.0, Method::GET, "/v1/social/bot/rules/{id}", &[&id])
    }

    /// `GET /v1/social/bot/rules/{id}/firings` - o histórico de disparos da regra.
    ///
    /// Cada disparo é uma regra numa interação: se a resposta privada saiu, se foi
    /// pulada (e por quê: intervalo por pessoa, quem pediu para sair, comentário
    /// já respondido) e o que aconteceu com a pública. Mais novos primeiro,
    /// paginado por cursor. A regra pode ter sido apagada: os disparos
    /// ficam, e o id de uma regra de outra organização devolve página vazia.
    ///
    /// - `id`: ID da regra (Snowflake)
    ///
    /// Rota: `GET /v1/social/bot/rules/{id}/firings`
    #[inline]
    pub fn list_bot_rule_firings(&self, id: &str) -> ops::BotRulesListBotRuleFirings {
        ops::BotRulesListBotRuleFirings(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/bot/rules/{id}/firings",
            &[&id],
        ))
    }

    /// `GET /v1/social/bot/rules` - as regras do Chat Bot da organização (keyset).
    ///
    /// Vêm na ordem em que o bot as avalia: prioridade menor primeiro e, no
    /// empate, a mais antiga. Só a primeira regra ligada que casa dispara.
    ///
    /// Rota: `GET /v1/social/bot/rules`
    #[inline]
    pub fn list_bot_rules(&self) -> ops::BotRulesListBotRules {
        ops::BotRulesListBotRules(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/bot/rules",
            &[],
        ))
    }

    /// `POST /v1/social/bot/test` - prova um texto de exemplo contra as regras.
    ///
    /// Responde qual regra dispararia se alguém comentasse esse texto, pela mesma
    /// escolha do motor (a primeira regra ligada que casa, na ordem de avaliação),
    /// e aponta a regra pausada que passaria na frente se estivesse ligada. Não
    /// grava nada, não envia nada, não fala com o Social: o intervalo por pessoa e
    /// "uma pessoa já respondeu" dependem de uma interação real e ficam de fora.
    ///
    /// Rota: `POST /v1/social/bot/test`
    #[inline]
    pub fn test_bot_rules(&self, body: &BotTestBody) -> Call<BotTestResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/bot/test", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/bot/rules/{id}` - substitui os campos editáveis.
    ///
    /// Substitui TODOS os campos, inclusive `status`: é por aqui que a regra liga
    /// e pausa. Campo ausente vale o padrão do contrato.
    ///
    /// - `id`: ID da regra (Snowflake)
    ///
    /// Rota: `PUT /v1/social/bot/rules/{id}`
    #[inline]
    pub fn update_bot_rule(&self, id: &str, body: &BotRuleDraft) -> Call<BotRule> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/social/bot/rules/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `social.helpdesk`. Acesso: `fz.social().helpdesk()`.
#[derive(Debug, Clone)]
pub struct Helpdesk(pub(crate) Ferrazio);

impl Helpdesk {
    /// `POST /v1/social/helpdesk/tickets/{id}/entries` - nota interna ou resposta
    /// registrada.
    ///
    /// A nota interna nunca vai ao cliente; a primeira resposta registrada marca a
    /// primeira resposta do prazo.
    ///
    /// - `id`: ID do chamado (Snowflake)
    ///
    /// Rota: `POST /v1/social/helpdesk/tickets/{id}/entries`
    #[inline]
    pub fn add_entry(&self, id: &str, body: &EntryBody) -> Call<HelpdeskTicketDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/helpdesk/tickets/{id}/entries",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/social/helpdesk/articles` - cria um artigo.
    ///
    /// Nasce em rascunho, a não ser que o corpo peça publicado.
    ///
    /// Rota: `POST /v1/social/helpdesk/articles`
    #[inline]
    pub fn create_article(&self, body: &ArticleBody) -> Call<HelpdeskArticleDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/helpdesk/articles", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/social/helpdesk/categories` - cria uma categoria.
    ///
    /// Nome único no tenant sem diferenciar caixa. Prazo ausente ou zero significa
    /// sem prazo.
    ///
    /// Rota: `POST /v1/social/helpdesk/categories`
    #[inline]
    pub fn create_category(&self, body: &HelpdeskCategoryBody) -> Call<HelpdeskCategoryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/helpdesk/categories", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/social/helpdesk/articles/{id}` - apaga o artigo.
    ///
    /// Apaga de vez.
    ///
    /// - `id`: ID do artigo (Snowflake)
    ///
    /// Rota: `DELETE /v1/social/helpdesk/articles/{id}`
    #[inline]
    pub fn delete_article(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/social/helpdesk/articles/{id}",
            &[&id],
        )
    }

    /// `GET /v1/social/helpdesk/articles/{id}` - um artigo.
    ///
    /// Inclui rascunho; a tela decide o que mostrar a quem.
    ///
    /// - `id`: ID do artigo (Snowflake)
    ///
    /// Rota: `GET /v1/social/helpdesk/articles/{id}`
    #[inline]
    pub fn get_article(&self, id: &str) -> Call<HelpdeskArticleDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/helpdesk/articles/{id}",
            &[&id],
        )
    }

    /// `GET /v1/social/helpdesk/tickets/{id}` - um chamado.
    ///
    /// Traz estado, prioridade, categoria, atendente, os prazos e se cada um
    /// estourou.
    ///
    /// - `id`: ID do chamado (Snowflake)
    ///
    /// Rota: `GET /v1/social/helpdesk/tickets/{id}`
    #[inline]
    pub fn get_ticket(&self, id: &str) -> Call<HelpdeskTicketDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/helpdesk/tickets/{id}",
            &[&id],
        )
    }

    /// `GET /v1/social/helpdesk/tickets/by-protocol/{protocol}` - o chamado pelo
    /// protocolo que o cliente cita.
    ///
    /// O protocolo é o número curto que o cliente recebe; procura só no tenant de
    /// quem chama.
    ///
    /// - `protocol`: Protocolo (ano seguido de seis dígitos)
    ///
    /// Rota: `GET /v1/social/helpdesk/tickets/by-protocol/{protocol}`
    #[inline]
    pub fn get_ticket_by_protocol(&self, protocol: &str) -> Call<HelpdeskTicketDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/social/helpdesk/tickets/by-protocol/{protocol}",
            &[&protocol],
        )
    }

    /// `GET /v1/social/helpdesk/articles` - a base de conhecimento.
    ///
    /// Paginado por cursor; filtra por estado, por categoria e por busca de texto
    /// em português, que acha pela raiz da palavra.
    ///
    /// Rota: `GET /v1/social/helpdesk/articles`
    #[inline]
    pub fn list_articles(&self) -> ops::HelpdeskListArticles {
        ops::HelpdeskListArticles(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/helpdesk/articles",
            &[],
        ))
    }

    /// `GET /v1/social/helpdesk/categories` - as categorias do tenant.
    ///
    /// Só as ativas, a não ser que `include_inactive` peça também as inativas. Cada
    /// categoria traz os prazos de primeira resposta e de solução, em minutos.
    ///
    /// Rota: `GET /v1/social/helpdesk/categories`
    #[inline]
    pub fn list_categories(&self) -> ops::HelpdeskListCategories {
        ops::HelpdeskListCategories(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/helpdesk/categories",
            &[],
        ))
    }

    /// `GET /v1/social/helpdesk/tickets/{id}/entries` - a linha do tempo.
    ///
    /// Em ordem cronológica: notas, respostas e cada mudança de estado, prioridade,
    /// categoria e atendente, com quem fez.
    ///
    /// - `id`: ID do chamado (Snowflake)
    ///
    /// Rota: `GET /v1/social/helpdesk/tickets/{id}/entries`
    #[inline]
    pub fn list_entries(&self, id: &str) -> ops::HelpdeskListEntries {
        ops::HelpdeskListEntries(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/helpdesk/tickets/{id}/entries",
            &[&id],
        ))
    }

    /// `GET /v1/social/helpdesk/tickets` - a fila de chamados.
    ///
    /// Paginado por cursor; filtra por estado, prioridade, categoria, atendente,
    /// conversa do Inbox e busca por assunto, nome de quem pediu ou protocolo. Cada
    /// chamado diz se estourou o prazo.
    ///
    /// Rota: `GET /v1/social/helpdesk/tickets`
    #[inline]
    pub fn list_tickets(&self) -> ops::HelpdeskListTickets {
        ops::HelpdeskListTickets(Call::json(
            &self.0,
            Method::GET,
            "/v1/social/helpdesk/tickets",
            &[],
        ))
    }

    /// `POST /v1/social/helpdesk/tickets` - abre um chamado com protocolo.
    ///
    /// Com `conversation_id`, o chamado herda o contato e, quando não vierem, o
    /// nome de quem pediu e o atendente da conversa.
    ///
    /// Rota: `POST /v1/social/helpdesk/tickets`
    #[inline]
    pub fn open_ticket(&self, body: &OpenTicketBody) -> ops::HelpdeskOpenTicket {
        let mut call = Call::json(&self.0, Method::POST, "/v1/social/helpdesk/tickets", &[]);
        call.set_json(body);
        ops::HelpdeskOpenTicket(call)
    }

    /// `POST /v1/social/helpdesk/tickets/{id}/rating` - registra a nota que o
    /// cliente deu. Só com o chamado resolvido ou encerrado; repetir substitui.
    ///
    /// Nota de 1 a 5 e comentário opcional.
    ///
    /// - `id`: ID do chamado (Snowflake)
    ///
    /// Rota: `POST /v1/social/helpdesk/tickets/{id}/rating`
    #[inline]
    pub fn rate_ticket(&self, id: &str, body: &RatingBody) -> Call<HelpdeskTicketDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/helpdesk/tickets/{id}/rating",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/helpdesk/articles/{id}` - substitui o artigo. A primeira
    /// publicação fica gravada mesmo que volte a rascunho.
    ///
    /// Substitui título, corpo, estado e categoria de uma vez.
    ///
    /// - `id`: ID do artigo (Snowflake)
    ///
    /// Rota: `PUT /v1/social/helpdesk/articles/{id}`
    #[inline]
    pub fn update_article(&self, id: &str, body: &ArticleBody) -> Call<HelpdeskArticleDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/helpdesk/articles/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/helpdesk/categories/{id}` - substitui a categoria. O novo
    /// prazo vale para os chamados abertos depois: o de quem já abriu fica
    /// congelado.
    ///
    /// Categoria inativa some do formulário de abertura e continua nos chamados
    /// antigos.
    ///
    /// - `id`: ID da categoria (Snowflake)
    ///
    /// Rota: `PUT /v1/social/helpdesk/categories/{id}`
    #[inline]
    pub fn update_category(
        &self,
        id: &str,
        body: &HelpdeskCategoryBody,
    ) -> Call<HelpdeskCategoryDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/social/helpdesk/categories/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/social/helpdesk/tickets/{id}` - estado, prioridade, categoria e
    /// atendente. Cada mudança vira um registro da linha do tempo.
    ///
    /// Só os campos enviados mudam. Encerrado é final: transição proibida devolve
    /// 412. Trocar a categoria recalcula o prazo a partir da abertura.
    ///
    /// - `id`: ID do chamado (Snowflake)
    ///
    /// Rota: `PATCH /v1/social/helpdesk/tickets/{id}`
    #[inline]
    pub fn update_ticket(&self, id: &str, body: &UpdateTicketBody) -> Call<HelpdeskTicketDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/social/helpdesk/tickets/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `social.public`. Acesso: `fz.social().public()`.
#[derive(Debug, Clone)]
pub struct Public(pub(crate) Ferrazio);

impl Public {
    /// A página pública do link de vínculo pergunta em laço.
    ///
    /// Sem sessão: a credencial é o token, no cabeçalho `X-Social-Link`. Responde
    /// só a situação e o desafio, nunca nome, número ou dado da conta. A página
    /// pergunta a cada poucos segundos.
    ///
    /// Rota: `GET /v1/social/public/connection-link` (pública)
    #[inline]
    pub fn get_public_connection_link(
        &self,
        x_social_link: &str,
    ) -> Call<SocialPublicConnectionLinkDto> {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/social/public/connection-link",
            &[],
        )
        .public();
        call.set_header("x-social-link", x_social_link);
        call
    }

    /// O estado da faixa da live. Sem sessão: a credencial é o
    /// token no cabeçalho `X-Social-Live`.
    ///
    /// Token ausente, desconhecido ou girado responde `404`. Nunca leva dado de conta nem de cliente.
    ///
    /// Rota: `GET /v1/social/public/live` (pública)
    #[inline]
    pub fn get_public_live(&self, x_social_live: &str) -> Call<SocialPublicLiveDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/social/public/live", &[]).public();
        call.set_header("x-social-live", x_social_live);
        call
    }

    /// Começa (ou recomeça) o vínculo pela página pública.
    ///
    /// Sem sessão, com o token no cabeçalho `X-Social-Link`. Sem número sai QR;
    /// com o número do aparelho, código de pareamento.
    ///
    /// Rota: `POST /v1/social/public/connection-link/start` (pública)
    #[inline]
    pub fn start_public_connection_link(
        &self,
        body: &SocialStartPublicLinkBody,
        x_social_link: &str,
    ) -> Call<SocialPublicConnectionLinkDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/social/public/connection-link/start",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-social-link", x_social_link);
        call
    }

    /// A faixa da live ao vivo: SSE com um aviso por
    /// mudança. A conferência do módulo é feita no primeiro aviso; enquanto ele
    /// não chega, nada sai.
    ///
    /// A credencial é o token no cabeçalho `X-Social-Live`, como na leitura da faixa.
    ///
    /// Rota: `GET /v1/social/public/live/stream` (pública)
    #[inline]
    pub fn watch_public_live(&self, x_social_live: &str) -> Call<RawResponse> {
        let mut call =
            Call::raw(&self.0, Method::GET, "/v1/social/public/live/stream", &[]).public();
        call.set_header("x-social-live", x_social_live);
        call
    }
}
