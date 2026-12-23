//! Rotas do módulo `vision`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    VisionAnnotationBody, VisionAnnotationDto, VisionAnnotationsDto, VisionAudiencePanelsDto,
    VisionCreateTemplateBody, VisionDatasetDto, VisionDatasetsDto, VisionDeviceBody,
    VisionDeviceDto, VisionDeviceFeedDto, VisionDeviceWithCodeDto, VisionDevicesDto,
    VisionDrillBody, VisionDuplicateBody, VisionFiltersBody, VisionFromTemplateBody,
    VisionLayoutBody, VisionLinkBody, VisionLinkWithTokenDto, VisionLinksDto, VisionMemberDto,
    VisionMembersDto, VisionOpenLinkBody, VisionPairBody, VisionPairDto, VisionPanelAudienceDto,
    VisionPanelAudiencesDto, VisionPanelDataDto, VisionPanelDto, VisionPreferencesBody,
    VisionPreviewBody, VisionPublicPanelDto, VisionRefreshDto, VisionRestoreBody,
    VisionSavePanelBody, VisionSaveThemeBody, VisionSetAudienceBody, VisionSetDatasetMemberBody,
    VisionSetMemberBody, VisionSourcesDto, VisionTemplateDto, VisionTemplatesDto, VisionThemeDto,
    VisionThemesDto, VisionTransferBody, VisionUpdateTemplateBody, VisionWidgetDataDto,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `vision`. Acesso: `fz.vision()`.
#[derive(Debug, Clone)]
pub struct Vision(pub(crate) Ferrazio);

impl Vision {
    /// Rotas de `vision.public`.
    pub fn public(&self) -> Public {
        Public(self.0.clone())
    }

    /// Deixa a organização sem tema padrão.
    ///
    /// Pede `vision.themes.manage`. Painel sem tema próprio volta à aparência do site; os temas continuam guardados.
    ///
    /// - `id`: Id do tema que deixa de ser o padrão
    ///
    /// Rota: `DELETE /v1/vision/themes/{id}/default`
    #[inline]
    pub fn clear_vision_default_theme(&self, id: &str) -> Call<VisionThemesDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/vision/themes/{id}/default",
            &[&id],
        )
    }

    /// Anota um ponto de um gráfico ("promoção de Natal"). Editor ou dono.
    ///
    /// O texto vai até 280 caracteres e fica preso a um widget e a um instante do
    /// eixo do tempo.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `POST /v1/vision/panels/{id}/annotations`
    #[inline]
    pub fn create_vision_annotation(
        &self,
        id: &str,
        body: &VisionAnnotationBody,
    ) -> Call<VisionAnnotationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/panels/{id}/annotations",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cria uma TV com os painéis em rodízio e devolve o código para digitar
    /// nela.
    ///
    /// O código volta uma vez, nesta resposta, e vale dez minutos.
    ///
    /// Rota: `POST /v1/vision/devices`
    #[inline]
    pub fn create_vision_device(&self, body: &VisionDeviceBody) -> Call<VisionDeviceWithCodeDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/devices", &[]);
        call.set_json(body);
        call
    }

    /// Cria um link público do painel, com prazo, senha opcional, recorte
    /// travado e as origens que podem incorporá-lo; com `audience`, um link de
    /// cliente, que mostra só as linhas daquele cliente final.
    ///
    /// Só o dono. O token volta uma vez, nesta resposta; o serviço guarda só o
    /// hash. Prazo de 1 a 365 dias, até 5 origens.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `POST /v1/vision/panels/{id}/links`
    #[inline]
    pub fn create_vision_link(
        &self,
        id: &str,
        body: &VisionLinkBody,
    ) -> Call<VisionLinkWithTokenDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/panels/{id}/links",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cria um painel vazio.
    ///
    /// Quem cria é o dono. A grade nasce vazia; os modelos da tela gravam os
    /// widgets logo em seguida pelo `PUT.../layout`.
    ///
    /// Rota: `POST /v1/vision/panels`
    #[inline]
    pub fn create_vision_panel(&self, body: &VisionSavePanelBody) -> ops::CreateVisionPanel {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/panels", &[]);
        call.set_json(body);
        ops::CreateVisionPanel(call)
    }

    /// Cria um painel a partir de um modelo.
    ///
    /// Cada fonte é conferida de novo com o acesso de quem pede: widget com fonte
    /// que essa pessoa não lê fica de fora e volta em `skipped_widgets`.
    ///
    /// - `id`: Id do modelo
    ///
    /// Rota: `POST /v1/vision/templates/{id}/panels`
    #[inline]
    pub fn create_vision_panel_from_template(
        &self,
        id: &str,
        body: &VisionFromTemplateBody,
    ) -> ops::CreateVisionPanelFromTemplate {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/templates/{id}/panels",
            &[&id],
        );
        call.set_json(body);
        ops::CreateVisionPanelFromTemplate(call)
    }

    /// Salva um painel como modelo.
    ///
    /// Guarda nome, agenda, filtros, aparência e a grade com a fonte e a
    /// formatação de cada widget. Exige editar o painel.
    ///
    /// Rota: `POST /v1/vision/templates`
    #[inline]
    pub fn create_vision_template(
        &self,
        body: &VisionCreateTemplateBody,
    ) -> Call<VisionTemplateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/templates", &[]);
        call.set_json(body);
        call
    }

    /// Cria um tema.
    ///
    /// O primeiro tema da organização vira o padrão.
    ///
    /// Rota: `POST /v1/vision/themes`
    #[inline]
    pub fn create_vision_theme(&self, body: &VisionSaveThemeBody) -> Call<VisionThemeDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/themes", &[]);
        call.set_json(body);
        call
    }

    /// Apaga uma anotação.
    ///
    /// Quem anotou, um editor ou o dono do painel.
    ///
    /// - `id`: Id do painel
    /// - `annotation_id`: Id da anotação
    ///
    /// Rota: `DELETE /v1/vision/panels/{id}/annotations/{annotation_id}`
    #[inline]
    pub fn delete_vision_annotation(&self, id: &str, annotation_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/vision/panels/{id}/annotations/{annotation_id}",
            &[&id, &annotation_id],
        )
    }

    /// Apaga um conjunto. Só o dono.
    ///
    /// Apaga as versões junto; os widgets que o usavam congelam (`orphaned`).
    ///
    /// - `id`: Id do conjunto
    ///
    /// Rota: `DELETE /v1/vision/datasets/{id}`
    #[inline]
    pub fn delete_vision_dataset(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vision/datasets/{id}", &[&id])
    }

    /// Apaga o painel. Só o dono; os links e as TVs dele param na hora.
    ///
    /// Apagado lógico: some da lista de todos que tinham papel. Outra pessoa
    /// recebe `403`.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `DELETE /v1/vision/panels/{id}`
    #[inline]
    pub fn delete_vision_panel(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vision/panels/{id}", &[&id])
    }

    /// Apaga um modelo.
    ///
    /// Só quem salvou apaga (403 para os outros). Os painéis já criados a partir dele continuam como estão.
    ///
    /// - `id`: Id do modelo
    ///
    /// Rota: `DELETE /v1/vision/templates/{id}`
    #[inline]
    pub fn delete_vision_template(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vision/templates/{id}", &[&id])
    }

    /// Apaga um tema.
    ///
    /// Os painéis que o usavam passam ao padrão da organização.
    ///
    /// - `id`: Id do tema
    ///
    /// Rota: `DELETE /v1/vision/themes/{id}`
    #[inline]
    pub fn delete_vision_theme(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vision/themes/{id}", &[&id])
    }

    /// O detalhe de um ponto: as linhas que somam a barra, a fatia ou o mês.
    ///
    /// Sem `next_column`, as linhas por trás do ponto (até 500). Com uma das
    /// `drill_columns` do widget, o mesmo número agrupado por ela, só do ponto
    /// (até 200). Coluna fora da lista: `422`. `pending` enquanto gera.
    ///
    /// - `id`: Id do painel
    /// - `widget_id`: Id do widget
    ///
    /// Rota: `POST /v1/vision/panels/{id}/widgets/{widget_id}/drill`
    #[inline]
    pub fn drill_vision_widget(
        &self,
        id: &str,
        widget_id: &str,
        body: &VisionDrillBody,
    ) -> Call<VisionWidgetDataDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/panels/{id}/widgets/{widget_id}/drill",
            &[&id, &widget_id],
        );
        call.set_json(body);
        call
    }

    /// Duplica um painel que quem pede vê. A cópia é de quem pediu; widget com
    /// fonte que essa pessoa não lê fica de fora.
    ///
    /// A cópia nasce com quem pediu como dono e sem as outras pessoas, os links
    /// e as TVs do original.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `POST /v1/vision/panels/{id}/duplicate`
    #[inline]
    pub fn duplicate_vision_panel(
        &self,
        id: &str,
        body: &VisionDuplicateBody,
    ) -> ops::DuplicateVisionPanel {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/panels/{id}/duplicate",
            &[&id],
        );
        call.set_json(body);
        ops::DuplicateVisionPanel(call)
    }

    /// Um conjunto.
    ///
    /// Com as colunas, as cinco últimas versões e os painéis que o usam.
    ///
    /// - `id`: Id do conjunto
    ///
    /// Rota: `GET /v1/vision/datasets/{id}`
    #[inline]
    pub fn get_vision_dataset(&self, id: &str) -> Call<VisionDatasetDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/datasets/{id}", &[&id])
    }

    /// Abre um painel (a grade, sem os dados).
    ///
    /// Com o papel de quem pede, a versão (para o `PUT`) e cada widget com a fonte,
    /// as opções e as colunas que ele entrega. Sem papel: `404`.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `GET /v1/vision/panels/{id}`
    #[inline]
    pub fn get_vision_panel(&self, id: &str) -> Call<VisionPanelDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/panels/{id}", &[&id])
    }

    /// Os dados do painel com os filtros escolhidos.
    ///
    /// Nunca consulta: lê as fotografias e pede as que faltam. A tela repergunta
    /// enquanto algum widget estiver `pending` ou `refreshing`. É `POST` porque
    /// os filtros são um objeto.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `POST /v1/vision/panels/{id}/data`
    #[inline]
    pub fn get_vision_panel_data(
        &self,
        id: &str,
        body: &VisionFiltersBody,
    ) -> Call<VisionPanelDataDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/panels/{id}/data", &[&id]);
        call.set_json(body);
        call
    }

    /// Um modelo de painel.
    ///
    /// Pede `vision.read`. Só aparece para quem o salvou ou, se publicado, para a organização; fora disso responde 404.
    ///
    /// - `id`: Id do modelo
    ///
    /// Rota: `GET /v1/vision/templates/{id}`
    #[inline]
    pub fn get_vision_template(&self, id: &str) -> Call<VisionTemplateDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/templates/{id}", &[&id])
    }

    /// Um tema.
    ///
    /// Pede `vision.read`. Traz os tokens, a marca, a marca d'água, o cabeçalho, o rodapé e a versão, que o PUT pede de volta.
    ///
    /// - `id`: Id do tema
    ///
    /// Rota: `GET /v1/vision/themes/{id}`
    #[inline]
    pub fn get_vision_theme(&self, id: &str) -> Call<VisionThemeDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/themes/{id}", &[&id])
    }

    /// As anotações dos gráficos do painel.
    ///
    /// Da mais nova para a mais antiga, com o widget, o instante e quem anotou.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `GET /v1/vision/panels/{id}/annotations`
    #[inline]
    pub fn list_vision_annotations(&self, id: &str) -> Call<VisionAnnotationsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/panels/{id}/annotations",
            &[&id],
        )
    }

    /// Os painéis da organização compartilhados com uma área, um grupo, um time
    /// ou um cargo (a ficha do cargo ou da área no IAM Center).
    ///
    /// Só o nome, o dono e o papel: abrir o painel continua pedindo papel nele.
    ///
    /// - `kind`: `unit`, `group`, `team` ou `role`
    /// - `audience_id`: Id do público no IAM
    ///
    /// Rota: `GET /v1/vision/audiences/{kind}/{audience_id}/panels`
    #[inline]
    pub fn list_vision_audience_panels(
        &self,
        kind: &str,
        audience_id: &str,
    ) -> Call<VisionAudiencePanelsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/audiences/{kind}/{audience_id}/panels",
            &[&kind, &audience_id],
        )
    }

    /// Com quem o painel está compartilhado além das pessoas: áreas, grupos,
    /// times e cargos do IAM.
    ///
    /// Qualquer papel vê a lista.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `GET /v1/vision/panels/{id}/audiences`
    #[inline]
    pub fn list_vision_audiences(&self, id: &str) -> Call<VisionPanelAudiencesDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/panels/{id}/audiences",
            &[&id],
        )
    }

    /// Quem pode usar o conjunto.
    ///
    /// Quem pode usar o conjunto em widget, além do dono.
    ///
    /// - `id`: Id do conjunto
    ///
    /// Rota: `GET /v1/vision/datasets/{id}/members`
    #[inline]
    pub fn list_vision_dataset_members(&self, id: &str) -> Call<VisionMembersDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/datasets/{id}/members",
            &[&id],
        )
    }

    /// Os conjuntos publicados pelo ETL que quem pede pode usar em widget.
    ///
    /// Os próprios e os liberados, com a versão corrente, o tamanho e os painéis
    /// que os usam.
    ///
    /// Rota: `GET /v1/vision/datasets`
    #[inline]
    pub fn list_vision_datasets(&self) -> Call<VisionDatasetsDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/datasets", &[])
    }

    /// As TVs de quem pede.
    ///
    /// Com os painéis em rodízio, o estado do pareamento e a última vez que a TV
    /// pediu dados.
    ///
    /// Rota: `GET /v1/vision/devices`
    #[inline]
    pub fn list_vision_devices(&self) -> Call<VisionDevicesDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/devices", &[])
    }

    /// Quem mudou o quê no painel, do mais recente para o mais antigo.
    ///
    /// Cada mudança com quem fez e quando, por cursor.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `GET /v1/vision/panels/{id}/history`
    #[inline]
    pub fn list_vision_history(&self, id: &str) -> ops::ListVisionHistory {
        ops::ListVisionHistory(Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/panels/{id}/history",
            &[&id],
        ))
    }

    /// Os links públicos do painel.
    ///
    /// Só o dono. O token nunca volta aqui: só no momento da criação.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `GET /v1/vision/panels/{id}/links`
    #[inline]
    pub fn list_vision_links(&self, id: &str) -> Call<VisionLinksDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/panels/{id}/links", &[&id])
    }

    /// As pessoas do painel.
    ///
    /// Com o papel de cada uma e quando entrou. Qualquer papel vê a lista.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `GET /v1/vision/panels/{id}/members`
    #[inline]
    pub fn list_vision_members(&self, id: &str) -> Call<VisionMembersDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/panels/{id}/members",
            &[&id],
        )
    }

    /// Lista os painéis que quem pede vê.
    ///
    /// Os seus e os compartilhados com você, do mais recente para o mais antigo,
    /// por cursor. A grade não vem na lista: vem ao abrir o painel.
    ///
    /// Rota: `GET /v1/vision/panels`
    #[inline]
    pub fn list_vision_panels(&self) -> ops::ListVisionPanels {
        ops::ListVisionPanels(Call::json(&self.0, Method::GET, "/v1/vision/panels", &[]))
    }

    /// As fontes que o construtor de widget oferece.
    ///
    /// Os datasets do sistema que quem pede lê e os conjuntos do ETL liberados
    /// para ela, com as colunas e o que cada uma permite.
    ///
    /// Rota: `GET /v1/vision/sources`
    #[inline]
    pub fn list_vision_sources(&self) -> Call<VisionSourcesDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/sources", &[])
    }

    /// Os modelos de painel que quem pede vê.
    ///
    /// Os que a pessoa salvou e os publicados para a organização. O modelo guarda
    /// a definição do painel, nunca o dado.
    ///
    /// Rota: `GET /v1/vision/templates`
    #[inline]
    pub fn list_vision_templates(&self) -> Call<VisionTemplatesDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/templates", &[])
    }

    /// Os temas da organização.
    ///
    /// A identidade visual que os painéis usam: cores, fonte, marca d'água,
    /// cabeçalho e rodapé.
    ///
    /// Rota: `GET /v1/vision/themes`
    #[inline]
    pub fn list_vision_themes(&self) -> Call<VisionThemesDto> {
        Call::json(&self.0, Method::GET, "/v1/vision/themes", &[])
    }

    /// As versões do painel, da mais recente: cada gravação guarda nome, agenda,
    /// filtros e a grade inteira (até 100 por painel).
    ///
    /// Qualquer papel vê.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `GET /v1/vision/panels/{id}/versions`
    #[inline]
    pub fn list_vision_versions(&self, id: &str) -> ops::ListVisionVersions {
        ops::ListVisionVersions(Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/panels/{id}/versions",
            &[&id],
        ))
    }

    /// A prévia do construtor: o widget como ficaria, antes de gravar.
    ///
    /// Não grava nada. A mesma fonte com os mesmos filtros devolve o mesmo
    /// pedido por 5 minutos: a tela repergunta enquanto vier `pending`.
    ///
    /// Rota: `POST /v1/vision/sources/preview`
    #[inline]
    pub fn preview_vision_source(&self, body: &VisionPreviewBody) -> Call<VisionWidgetDataDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/sources/preview", &[]);
        call.set_json(body);
        call
    }

    /// Pede todos os widgets de novo, com os filtros em uso. Uma vez por minuto
    /// por painel.
    ///
    /// Só marca as fotografias como pedidas; quem consulta é o laço do serviço.
    /// Mais de uma vez por minuto: `429`. Passou do teto de atualizações do dia
    /// do plano: `402` com `x-fz-module: plan_limit`.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `POST /v1/vision/panels/{id}/refresh`
    #[inline]
    pub fn refresh_vision_panel(
        &self,
        id: &str,
        body: &VisionFiltersBody,
    ) -> Call<VisionRefreshDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/panels/{id}/refresh",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Tira um público do painel. Quem só via o painel por ele perde o acesso na
    /// hora.
    ///
    /// Só o dono.
    ///
    /// - `id`: Id do painel
    /// - `kind`: `unit`, `group`, `team` ou `role`
    /// - `audience_id`: Id do público no IAM
    ///
    /// Rota: `DELETE /v1/vision/panels/{id}/audiences/{kind}/{audience_id}`
    #[inline]
    pub fn remove_vision_audience(&self, id: &str, kind: &str, audience_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/vision/panels/{id}/audiences/{kind}/{audience_id}",
            &[&id, &kind, &audience_id],
        )
    }

    /// Tira o acesso de alguém ao conjunto.
    ///
    /// O dono tira qualquer um; cada um pode sair sozinho. Widget que essa pessoa
    /// publicou com o conjunto congela.
    ///
    /// - `id`: Id do conjunto
    /// - `user_id`: Usuário a tirar
    ///
    /// Rota: `DELETE /v1/vision/datasets/{id}/members/{user_id}`
    #[inline]
    pub fn remove_vision_dataset_member(&self, id: &str, user_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/vision/datasets/{id}/members/{user_id}",
            &[&id, &user_id],
        )
    }

    /// Tira alguém do painel. Qualquer um sai sozinho; tirar outra pessoa é do
    /// dono.
    ///
    /// O dono não sai: antes passa o painel a outra pessoa. Links e TVs criados
    /// por quem saiu deixam de abrir.
    ///
    /// - `id`: Id do painel
    /// - `user_id`: Usuário a tirar
    ///
    /// Rota: `DELETE /v1/vision/panels/{id}/members/{user_id}`
    #[inline]
    pub fn remove_vision_member(&self, id: &str, user_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/vision/panels/{id}/members/{user_id}",
            &[&id, &user_id],
        )
    }

    /// Volta o painel a uma versão guardada. Editor ou dono.
    ///
    /// A grade da versão é conferida com o acesso de quem volta, como numa
    /// gravação comum; uma fonte que essa pessoa não lê recusa a volta inteira.
    /// Nada é apagado: a volta vira uma versão nova.
    ///
    /// - `id`: Id do painel
    /// - `version`: A versão a que voltar
    ///
    /// Rota: `POST /v1/vision/panels/{id}/versions/{version}/restore`
    #[inline]
    pub fn restore_vision_version(
        &self,
        id: &str,
        version: i64,
        body: &VisionRestoreBody,
    ) -> Call<VisionPanelDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/panels/{id}/versions/{version}/restore",
            &[&id, &version],
        );
        call.set_json(body);
        call
    }

    /// Desliga uma TV.
    ///
    /// A TV recebe `404` na volta seguinte.
    ///
    /// - `id`: Id da TV
    ///
    /// Rota: `DELETE /v1/vision/devices/{id}`
    #[inline]
    pub fn revoke_vision_device(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vision/devices/{id}", &[&id])
    }

    /// Revoga um link público.
    ///
    /// Só o dono. Quem abrir o link depois recebe `404`.
    ///
    /// - `id`: Id do painel
    /// - `link_id`: Id do link
    ///
    /// Rota: `DELETE /v1/vision/panels/{id}/links/{link_id}`
    #[inline]
    pub fn revoke_vision_link(&self, id: &str, link_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/vision/panels/{id}/links/{link_id}",
            &[&id, &link_id],
        )
    }

    /// Grava a grade inteira. Widget fora da lista é removido; fonte nova ou
    /// alterada passa a rodar com o acesso de quem gravou.
    ///
    /// Até 30 widgets numa grade de 12 colunas. A `version` lida volta no corpo;
    /// se outra pessoa gravou antes, `409`. Editor ou dono.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `PUT /v1/vision/panels/{id}/layout`
    #[inline]
    pub fn save_vision_layout(&self, id: &str, body: &VisionLayoutBody) -> Call<VisionPanelDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/vision/panels/{id}/layout",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Busca áreas, grupos, times e cargos da organização para compartilhar um
    /// painel.
    ///
    /// Com quantas pessoas ativas cada um alcança hoje.
    ///
    /// Rota: `GET /v1/vision/audiences`
    #[inline]
    pub fn search_vision_audiences(&self) -> ops::SearchVisionAudiences {
        ops::SearchVisionAudiences(Call::json(
            &self.0,
            Method::GET,
            "/v1/vision/audiences",
            &[],
        ))
    }

    /// Compartilha o painel com uma área, um grupo, um time ou um cargo, ou troca
    /// o papel dele.
    ///
    /// Quem está no público hoje passa a ter o papel, quem entrar depois também,
    /// e quem sai perde. A área inclui as de baixo; o grupo, os times dele. O
    /// papel dado direto a uma pessoa vale sobre o do público. Só o dono.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `PUT /v1/vision/panels/{id}/audiences`
    #[inline]
    pub fn set_vision_audience(
        &self,
        id: &str,
        body: &VisionSetAudienceBody,
    ) -> Call<VisionPanelAudienceDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/vision/panels/{id}/audiences",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Deixa alguém da organização usar o conjunto em widget.
    ///
    /// Só o dono. Usar o conjunto não dá acesso aos painéis de ninguém.
    ///
    /// - `id`: Id do conjunto
    ///
    /// Rota: `PUT /v1/vision/datasets/{id}/members`
    #[inline]
    pub fn set_vision_dataset_member(
        &self,
        id: &str,
        body: &VisionSetDatasetMemberBody,
    ) -> Call<VisionMemberDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/vision/datasets/{id}/members",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Faz do tema o padrão da organização.
    ///
    /// Pede `vision.themes.manage`. Painel sem tema próprio passa a ser pintado por este; o padrão anterior deixa de ser.
    ///
    /// - `id`: Id do tema
    ///
    /// Rota: `PUT /v1/vision/themes/{id}/default`
    #[inline]
    pub fn set_vision_default_theme(&self, id: &str) -> Call<VisionThemesDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/vision/themes/{id}/default",
            &[&id],
        )
    }

    /// Dá ou troca o papel de alguém da organização no painel.
    ///
    /// Papel `editor` ou `viewer`, pelo vínculo da pessoa (`/v1/members`). Só o
    /// dono; o dono troca de mãos pelo `transfer`.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `PUT /v1/vision/panels/{id}/members`
    #[inline]
    pub fn set_vision_member(&self, id: &str, body: &VisionSetMemberBody) -> Call<VisionMemberDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/vision/panels/{id}/members",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Marca o painel como favorito ou página inicial de quem pede.
    ///
    /// Vale só para quem pede; a página inicial mostra até três painéis marcados.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `PUT /v1/vision/panels/{id}/preferences`
    #[inline]
    pub fn set_vision_preferences(
        &self,
        id: &str,
        body: &VisionPreferencesBody,
    ) -> Call<VisionPanelDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/vision/panels/{id}/preferences",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Publica um modelo para a organização.
    ///
    /// Pede `vision.themes.manage`. Depois disso toda pessoa da organização com `vision.read` vê o modelo e pode criar painel a partir dele.
    ///
    /// - `id`: Id do modelo
    ///
    /// Rota: `PUT /v1/vision/templates/{id}/shared`
    #[inline]
    pub fn share_vision_template(&self, id: &str) -> Call<VisionTemplateDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/vision/templates/{id}/shared",
            &[&id],
        )
    }

    /// Passa o painel para outra pessoa que já tem papel nele.
    ///
    /// Só o dono. A pessoa nova vira dona e o antigo dono fica editor.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `POST /v1/vision/panels/{id}/transfer`
    #[inline]
    pub fn transfer_vision_panel(
        &self,
        id: &str,
        body: &VisionTransferBody,
    ) -> Call<VisionPanelDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vision/panels/{id}/transfer",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Recolhe um modelo publicado: volta a ser só de quem salvou.
    ///
    /// Pede `vision.themes.manage`. Os painéis já criados a partir dele não mudam.
    ///
    /// - `id`: Id do modelo
    ///
    /// Rota: `DELETE /v1/vision/templates/{id}/shared`
    #[inline]
    pub fn unshare_vision_template(&self, id: &str) -> Call<VisionTemplateDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/vision/templates/{id}/shared",
            &[&id],
        )
    }

    /// Troca o nome, os painéis e o tempo de rodízio de uma TV.
    ///
    /// De um painel ao teto, todos que quem pede vê, sem repetir; o rodízio vai
    /// de 15 a 600 segundos.
    ///
    /// - `id`: Id da TV
    ///
    /// Rota: `PUT /v1/vision/devices/{id}`
    #[inline]
    pub fn update_vision_device(&self, id: &str, body: &VisionDeviceBody) -> Call<VisionDeviceDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/vision/devices/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Edita nome, descrição, agenda e filtros. Pede papel de editor ou dono.
    ///
    /// A agenda aceita 0, 15, 30, 60, 180, 360, 720 ou 1440 minutos; a diária
    /// aceita horário fixo, e qualquer agenda aceita só alguns dias da semana. A `version` lida volta no
    /// corpo; se outra pessoa gravou antes, `409`.
    ///
    /// - `id`: Id do painel
    ///
    /// Rota: `PUT /v1/vision/panels/{id}`
    #[inline]
    pub fn update_vision_panel(
        &self,
        id: &str,
        body: &VisionSavePanelBody,
    ) -> Call<VisionPanelDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/vision/panels/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Troca nome e descrição de um modelo.
    ///
    /// Só quem salvou altera (403 para os outros). Mande a versão lida; nome repetido na organização responde 409 `template_name_taken`.
    ///
    /// - `id`: Id do modelo
    ///
    /// Rota: `PUT /v1/vision/templates/{id}`
    #[inline]
    pub fn update_vision_template(
        &self,
        id: &str,
        body: &VisionUpdateTemplateBody,
    ) -> Call<VisionTemplateDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/vision/templates/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Edita um tema.
    ///
    /// Troca o conteúdo inteiro; mande a versão lida.
    ///
    /// - `id`: Id do tema
    ///
    /// Rota: `PUT /v1/vision/themes/{id}`
    #[inline]
    pub fn update_vision_theme(
        &self,
        id: &str,
        body: &VisionSaveThemeBody,
    ) -> Call<VisionThemeDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/vision/themes/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `vision.public`. Acesso: `fz.vision().public()`.
#[derive(Debug, Clone)]
pub struct Public(pub(crate) Ferrazio);

impl Public {
    /// A casca de incorporar um painel em outro site.
    ///
    /// É o endereço que vai no `<iframe>` do site de quem integra
    /// (`/sv/embed/<token>` no front, que repassa o token no cabeçalho
    /// `X-Vision-Link`). Abre o link sem senha para saber as origens que a dona
    /// liberou e responde só um quadro de tela cheia para `/sv/quadro/<token>`,
    /// com `frame-ancestors` dessas origens. Link sem origem, com senha, vencido
    /// ou revogado: ninguém emoldura (`'none'`). Quem decide as origens é o
    /// serviço; aqui só se escreve a resposta, e cada origem passa de novo pela
    /// forma `https://host[:porta]` antes de entrar no cabeçalho.
    ///
    /// Rota: `GET /v1/vision/public/embed` (pública)
    #[inline]
    pub fn embed_vision_link(&self, x_vision_link: &str) -> Call<RawResponse> {
        let mut call = Call::raw(&self.0, Method::GET, "/v1/vision/public/embed", &[]).public();
        call.set_header("x-vision-link", x_vision_link);
        call
    }

    /// O que a TV mostra agora.
    ///
    /// Sem sessão, pelo token do cabeçalho `X-Vision-Device`. Painel que quem
    /// pareou deixou de ver sai do rodízio; dono que saiu da organização desliga a
    /// TV, e o escopo sem o módulo `vision` também.
    ///
    /// Rota: `GET /v1/vision/public/feed` (pública)
    #[inline]
    pub fn get_vision_device_feed(&self, x_vision_device: &str) -> Call<VisionDeviceFeedDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/vision/public/feed", &[]).public();
        call.set_header("x-vision-device", x_vision_device);
        call
    }

    /// Abre um painel pelo link público.
    ///
    /// Sem sessão, pelo token do cabeçalho `X-Vision-Link`. É `POST` porque a
    /// senha, quando há, vai no corpo. O que se vê é o recorte travado do link,
    /// com o acesso de quem o criou: dono que perdeu o papel no painel ou saiu da
    /// organização fecha o link, e o escopo sem o módulo `vision` também.
    ///
    /// Rota: `POST /v1/vision/public/link` (pública)
    #[inline]
    pub fn open_vision_link(
        &self,
        body: &VisionOpenLinkBody,
        x_vision_link: &str,
    ) -> Call<VisionPublicPanelDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/public/link", &[]).public();
        call.set_json(body);
        call.set_header("x-vision-link", x_vision_link);
        call
    }

    /// Pareia a TV com o código mostrado na tela de TVs.
    ///
    /// Sem sessão. O código vale dez minutos; a TV guarda o token e o manda em
    /// `X-Vision-Device` a cada volta. Resposta perdida se resolve repetindo o
    /// mesmo código: até a primeira leitura da TV ele troca de novo, com token
    /// novo.
    ///
    /// Rota: `POST /v1/vision/public/pair` (pública)
    #[inline]
    pub fn pair_vision_device(&self, body: &VisionPairBody) -> Call<VisionPairDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vision/public/pair", &[]).public();
        call.set_json(body);
        call
    }
}
