//! Rotas do módulo `flow`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    CreateFlowBody, DatasetListDto, DeletedDto, EtlConnectionListDto, EtlCreatePipelineBody,
    EtlLocalityPolicyBody, EtlLocalityPolicyDto, EtlPipelineDto, EtlPlanCheckDto, EtlPreviewBody,
    EtlPreviewDto, EtlRunDto, EtlScheduleBody, EtlScheduleDto, EtlStartLocalRunBody,
    EtlStartRunBody, EtlUpdatePipelineBody, EtlValidateBody, FlowDto, FlowPresetDto, FlowRunDto,
    FlowVersionDto, FlowVocabulary, InboundEndpointDto, InboundReceiptDto, ManualRunDto,
    RunFlowBody, TestFlowBody, UpdateFlowBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `flow`. Acesso: `fz.flow()`.
#[derive(Debug, Clone)]
pub struct Flow(pub(crate) Ferrazio);

impl Flow {
    /// Arquiva uma transformação.
    ///
    /// Ela sai da lista e não roda mais, nem pela tela nem pela agenda; o
    /// histórico de execuções e os arquivos de resultado ficam.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `POST /v1/flow/etl/pipelines/{id}/archive`
    #[inline]
    pub fn archive_etl_pipeline(&self, id: &str) -> Call<EtlPipelineDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/flow/etl/pipelines/{id}/archive",
            &[&id],
        )
    }

    /// Cancela uma execução.
    ///
    /// A que está na fila sai dela; a que está rodando para no próximo ponto de
    /// conferência do agente. Execução cancelada não é cobrada.
    ///
    /// - `id`: Id da execução
    ///
    /// Rota: `POST /v1/flow/etl/runs/{id}/cancel`
    #[inline]
    pub fn cancel_etl_run(&self, id: &str) -> Call<EtlRunDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/flow/etl/runs/{id}/cancel",
            &[&id],
        )
    }

    /// Cria uma transformação.
    ///
    /// Desenho que ainda não compila é gravado como rascunho e volta com os
    /// defeitos em `check`: a pessoa salva no meio do trabalho e roda depois.
    ///
    /// Com `Idempotency-Key`, a repetição do mesmo pedido devolve
    /// a transformação da primeira vez em vez de criar outra igual.
    ///
    /// Rota: `POST /v1/flow/etl/pipelines`
    #[inline]
    pub fn create_etl_pipeline(&self, body: &EtlCreatePipelineBody) -> ops::CreateEtlPipeline {
        let mut call = Call::json(&self.0, Method::POST, "/v1/flow/etl/pipelines", &[]);
        call.set_json(body);
        ops::CreateEtlPipeline(call)
    }

    /// Cria uma agenda para uma transformação.
    ///
    /// Cada passo que lê arquivo recebe um arquivo fixo ou uma pasta, e pelo
    /// menos um recebe pasta: arquivo do Files não muda depois de enviado, então
    /// uma agenda só de arquivos fixos rodaria sempre a mesma coisa. Arquivos e
    /// pastas são conferidos com o acesso de quem salva, que vira a dona.
    ///
    /// Com `Idempotency-Key`, a repetição do mesmo pedido devolve
    /// a agenda da primeira vez em vez de uma segunda, que rodaria e cobraria
    /// duas vezes por hora marcada.
    ///
    /// Rota: `POST /v1/flow/etl/schedules`
    #[inline]
    pub fn create_etl_schedule(&self, body: &EtlScheduleBody) -> ops::CreateEtlSchedule {
        let mut call = Call::json(&self.0, Method::POST, "/v1/flow/etl/schedules", &[]);
        call.set_json(body);
        ops::CreateEtlSchedule(call)
    }

    /// Cria um fluxo.
    ///
    /// O desenho é validado no serviço, e não só na tela: um gatilho fora do
    /// catálogo, uma condição sobre campo que o evento não carrega ou uma ação sem
    /// destino produzem um fluxo que **nunca dispara**, e "não disparou" é
    /// indistinguível de "o evento não ocorreu".
    ///
    /// # O escopo do fluxo
    ///
    /// `organization_id` ausente = vale para **todas** as empresas do tenant;
    /// preenchido = só para aquela. Os fluxos **se somam**: quem opera dentro de
    /// uma empresa é alcançado pelos globais e pelos dela.
    ///
    /// Criar o global pede também `flow.global.write`: sem ela,
    /// `403` antes do serviço.
    ///
    /// ⚠️ O campo é conferido contra o **vínculo** do usuário da sessão,
    /// como já era em hooks, archive e mailer. Sem isso, qualquer membro do tenant
    /// gravaria configuração que passa a valer para uma empresa-irmã da qual não
    /// participa - o isolamento de tenant seguiria de pé e o de organização, não.
    ///
    /// Rota: `POST /v1/flow/flows`
    #[inline]
    pub fn create_flow(&self, body: &CreateFlowBody) -> ops::CreateFlow {
        let mut call = Call::json(&self.0, Method::POST, "/v1/flow/flows", &[]);
        call.set_json(body);
        ops::CreateFlow(call)
    }

    /// Apaga uma agenda.
    ///
    /// As execuções que ela já pediu seguem; só as voltas seguintes deixam de
    /// acontecer.
    ///
    /// - `id`: Id da agenda
    ///
    /// Rota: `DELETE /v1/flow/etl/schedules/{id}`
    #[inline]
    pub fn delete_etl_schedule(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/flow/etl/schedules/{id}",
            &[&id],
        )
    }

    /// Remove um fluxo.
    ///
    /// O desenho some, e com ele o roteamento que ele descrevia. Quem quer só
    /// parar de disparar desativa o fluxo, que é reversível.
    ///
    /// Repetir a remoção (a resposta se perdeu, o cliente repete) responde `200`
    /// como a primeira, e não `404`: o `404` fica
    /// para o que nunca existiu ou não está no alcance.
    ///
    /// Fluxo global pede também `flow.global.write`, aplicada
    /// pelo serviço.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `DELETE /v1/flow/flows/{id}`
    #[inline]
    pub fn delete_flow(&self, id: &str) -> Call<DeletedDto> {
        Call::json(&self.0, Method::DELETE, "/v1/flow/flows/{id}", &[&id])
    }

    /// Lê onde as execuções da organização podem rodar.
    ///
    /// A tela do ETL usa para oferecer só o que a política deixa; a de
    /// "Servidores da empresa", para mostrar e mudar a política.
    ///
    /// Rota: `GET /v1/flow/etl/locality-policy`
    #[inline]
    pub fn get_etl_locality_policy(&self) -> Call<EtlLocalityPolicyDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/etl/locality-policy", &[])
    }

    /// Lê uma transformação, com a conferência do desenho.
    ///
    /// A conferência diz se o desenho compila e, se não, quais defeitos tem e em
    /// que passo, para a tela marcar o bloco certo.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `GET /v1/flow/etl/pipelines/{id}`
    #[inline]
    pub fn get_etl_pipeline(&self, id: &str) -> Call<EtlPipelineDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/etl/pipelines/{id}", &[&id])
    }

    /// Lê uma execução.
    ///
    /// Traz a situação, as tentativas, os arquivos de resultado no Files e as
    /// linhas recusadas pelas regras de leitura.
    ///
    /// - `id`: Id da execução
    ///
    /// Rota: `GET /v1/flow/etl/runs/{id}`
    #[inline]
    pub fn get_etl_run(&self, id: &str) -> Call<EtlRunDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/etl/runs/{id}", &[&id])
    }

    /// Lê uma agenda.
    ///
    /// Traz a hora e o fuso, as fontes de cada passo (arquivo fixo ou pasta), a
    /// próxima volta e o resultado da última.
    ///
    /// - `id`: Id da agenda
    ///
    /// Rota: `GET /v1/flow/etl/schedules/{id}`
    #[inline]
    pub fn get_etl_schedule(&self, id: &str) -> Call<EtlScheduleDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/etl/schedules/{id}", &[&id])
    }

    /// Um fluxo pelo id.
    ///
    /// Fluxo de outro tenant responde **404**, nunca 403: distinguir "não existe" de
    /// "não é seu" confirmaria a existência de configuração alheia.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `GET /v1/flow/flows/{id}`
    #[inline]
    pub fn get_flow(&self, id: &str) -> Call<FlowDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/flows/{id}", &[&id])
    }

    /// Uma volta, com o corpo do fato em `event_payload`.
    ///
    /// É o detalhe da tela de execuções: os passos com instante e promessa feita a
    /// cada executor, e o fato como chegou. Volta de um fluxo fora do alcance é
    /// `404`, a mesma resposta de uma que não existe.
    ///
    /// - `id`: Id da volta
    ///
    /// Rota: `GET /v1/flow/runs/{id}`
    #[inline]
    pub fn get_flow_run(&self, id: &str) -> Call<FlowRunDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/runs/{id}", &[&id])
    }

    /// O desenho de então, pelo número da versão.
    ///
    /// Devolve o grafo congelado daquela versão, não o grafo corrente: é o que
    /// permite ler uma execução antiga pelo desenho que valia quando ela rodou. O
    /// número começa em 1 e só avança quando o grafo muda.
    ///
    /// - `id`: Id do fluxo
    /// - `version`: Numero da versao, a partir de 1
    ///
    /// Rota: `GET /v1/flow/flows/{id}/versions/{version}`
    #[inline]
    pub fn get_flow_version(&self, id: &str, version: i32) -> Call<FlowVersionDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/flow/flows/{id}/versions/{version}",
            &[&id, &version],
        )
    }

    /// O endereço do gatilho "Webhook recebido" do fluxo.
    ///
    /// O `flow` cria o token na primeira leitura depois de o fluxo ser gravado
    /// com o gatilho, e devolve o mesmo nas seguintes. O token é endereço, não
    /// credencial: quem protege a chamada é a conferência por HMAC ou header.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `GET /v1/flow/flows/{id}/inbound`
    #[inline]
    pub fn get_inbound_endpoint(&self, id: &str) -> Call<InboundEndpointDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/flows/{id}/inbound", &[&id])
    }

    /// Lê onde está um disparo à mão.
    ///
    /// O pedido do "Testar" ou do "Executar agora": a tela pergunta
    /// até `run_id` chegar (ou o pedido parar em `dropped`/`dead`) e abre a volta.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/flow/manual-runs/{id}`
    #[inline]
    pub fn get_manual_run(&self, id: &str) -> Call<ManualRunDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/manual-runs/{id}", &[&id])
    }

    /// Lê um modelo pronto.
    ///
    /// Diz, por fluxo do modelo, se ele já está instalado na organização da
    /// sessão e qual é o fluxo. Instalado é o fluxo criado pelo modelo e ainda
    /// vivo, mesmo que tenha sido editado ou renomeado depois.
    ///
    /// - `key`: Chave do modelo pronto (ex.: subscription_reminders)
    ///
    /// Rota: `GET /v1/flow/presets/{key}`
    #[inline]
    pub fn get_preset(&self, key: &str) -> Call<FlowPresetDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/presets/{key}", &[&key])
    }

    /// `GET /v1/flow/vocabulary` - o vocabulário dos blocos.
    ///
    /// Os gatilhos (os fatos do catálogo de eventos, o webhook recebido e a
    /// agenda) com os campos que cada um entrega, as ações com o que cada uma
    /// pede para ser configurada (destino, destinatário, autoridade exigida,
    /// gatilhos aceitos), os operadores de condição e as listas fechadas. É a
    /// mesma tabela que valida o desenho ao gravar.
    ///
    /// Rota: `GET /v1/flow/vocabulary`
    #[inline]
    pub fn get_vocabulary(&self) -> Call<FlowVocabulary> {
        Call::json(&self.0, Method::GET, "/v1/flow/vocabulary", &[])
    }

    /// Instala um modelo pronto na organização da sessão.
    ///
    /// Cada fluxo do modelo vira um fluxo comum da organização, gravado em nome
    /// de quem pediu e editável como qualquer outro. Repetir é seguro: o fluxo
    /// já instalado volta como está, sem ser tocado. Um fluxo cujo nome já é de
    /// outro fluxo da organização volta com `installed = false` e o motivo, e os
    /// demais são instalados.
    ///
    /// Pede, além de `flow.create`, a autoridade de cada efeito que os fluxos do
    /// modelo contêm, como a gravação de um desenho pela tela.
    ///
    /// - `key`: Chave do modelo pronto (ex.: subscription_reminders)
    ///
    /// Rota: `POST /v1/flow/presets/{key}/install`
    #[inline]
    pub fn install_preset(&self, key: &str) -> Call<FlowPresetDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/flow/presets/{key}/install",
            &[&key],
        )
    }

    /// Lista as conexões de banco de dados dos servidores da empresa.
    ///
    /// É o que o editor oferece na fonte "Banco de dados". Vazia
    /// quando a organização não tem servidor da empresa ou nenhum anunciou
    /// conexão. Servidor revogado não conta.
    ///
    /// Rota: `GET /v1/flow/etl/connections`
    #[inline]
    pub fn list_etl_connections(&self) -> Call<EtlConnectionListDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/etl/connections", &[])
    }

    /// Lista os dados do sistema que a fonte "Dados do sistema" pode ler.
    ///
    /// Só os datasets cuja ação de leitura (`sales.read`, `person.read`...) quem
    /// pede tem na organização, com escopo inteiro. Sem organização na sessão a
    /// lista vem vazia.
    ///
    /// Rota: `GET /v1/flow/etl/datasets`
    #[inline]
    pub fn list_etl_datasets(&self) -> Call<DatasetListDto> {
        Call::json(&self.0, Method::GET, "/v1/flow/etl/datasets", &[])
    }

    /// Lista as transformações da organização.
    ///
    /// Da mais recente para a mais antiga, por cursor. A conferência de cada
    /// desenho não vem na lista: vem ao abrir uma transformação.
    ///
    /// Rota: `GET /v1/flow/etl/pipelines`
    #[inline]
    pub fn list_etl_pipelines(&self) -> ops::ListEtlPipelines {
        ops::ListEtlPipelines(Call::json(
            &self.0,
            Method::GET,
            "/v1/flow/etl/pipelines",
            &[],
        ))
    }

    /// Lista as execuções da organização, ou de uma transformação.
    ///
    /// Da mais recente para a mais antiga, por cursor. Com `pipeline_id`, só as
    /// daquela transformação.
    ///
    /// Rota: `GET /v1/flow/etl/runs`
    #[inline]
    pub fn list_etl_runs(&self) -> ops::ListEtlRuns {
        ops::ListEtlRuns(Call::json(&self.0, Method::GET, "/v1/flow/etl/runs", &[]))
    }

    /// Lista as agendas da organização, ou de uma transformação.
    ///
    /// Da mais recente para a mais antiga, por cursor, com a próxima volta e o
    /// resultado da última de cada uma.
    ///
    /// Rota: `GET /v1/flow/etl/schedules`
    #[inline]
    pub fn list_etl_schedules(&self) -> ops::ListEtlSchedules {
        ops::ListEtlSchedules(Call::json(
            &self.0,
            Method::GET,
            "/v1/flow/etl/schedules",
            &[],
        ))
    }

    /// A trilha de execução de um fluxo.
    ///
    /// Cada volta carrega a **versão do desenho** que rodou, e não só o id do
    /// fluxo: é o par que torna a trilha auditável depois de qualquer edição.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `GET /v1/flow/flows/{id}/runs`
    #[inline]
    pub fn list_flow_runs(&self, id: &str) -> ops::ListFlowRuns {
        ops::ListFlowRuns(Call::json(
            &self.0,
            Method::GET,
            "/v1/flow/flows/{id}/runs",
            &[&id],
        ))
    }

    /// Lista os fluxos do tenant.
    ///
    /// Inclui os **desativados**: esconder o desativado faria desativar equivaler a
    /// apagar, porque ninguém conseguiria encontrá-lo para reativar.
    ///
    /// Rota: `GET /v1/flow/flows`
    #[inline]
    pub fn list_flows(&self) -> ops::ListFlows {
        ops::ListFlows(Call::json(&self.0, Method::GET, "/v1/flow/flows", &[]))
    }

    /// Histórico de desenhos de um fluxo.
    ///
    /// É o que responde "por que este e-mail saiu em agosto?": a trilha aponta para
    /// o fluxo, e o grafo do fluxo é o de **hoje**. Sem o congelado, abrir a volta
    /// antiga mostraria um desenho coerente que simplesmente não é o que rodou.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `GET /v1/flow/flows/{id}/versions`
    #[inline]
    pub fn list_flow_versions(&self, id: &str) -> ops::ListFlowVersions {
        ops::ListFlowVersions(Call::json(
            &self.0,
            Method::GET,
            "/v1/flow/flows/{id}/versions",
            &[&id],
        ))
    }

    /// As execuções de todos os fluxos que a sessão enxerga.
    ///
    /// É a tela de "o que rodou": cada volta com os passos, o desfecho e o
    /// instante de cada passo. O alcance é o dos fluxos: a sessão de uma empresa
    /// vê as voltas dos fluxos globais e dos dela, nunca as de uma irmã. O corpo
    /// do fato não vem aqui (`event_payload` é `null`); ele está no detalhe.
    ///
    /// Rota: `GET /v1/flow/runs`
    #[inline]
    pub fn list_runs(&self) -> ops::ListRuns {
        ops::ListRuns(Call::json(&self.0, Method::GET, "/v1/flow/runs", &[]))
    }

    /// Prévia de um desenho, salvo ou não.
    ///
    /// Roda o desenho sobre o começo de cada arquivo (até 256 KiB por fonte) e
    /// devolve as primeiras linhas de cada passo. O motor é o mesmo da execução,
    /// com tetos menores e prazo curto: o que a execução recusaria, a prévia
    /// recusa. Coluna que falta no arquivo não é erro do pedido: volta `200` com
    /// `error_code`.
    ///
    /// Rota: `POST /v1/flow/etl/plans/preview`
    #[inline]
    pub fn preview_etl_plan(&self, body: &EtlPreviewBody) -> Call<EtlPreviewDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/flow/etl/plans/preview", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/flow/inbound/{token}`: alguém de fora chama o fluxo. **Sem
    /// sessão.**
    ///
    /// O `202` só sai com a chamada gravada.
    ///
    /// - `token`: Token do endereco do fluxo
    ///
    /// Rota: `POST /v1/flow/inbound/{token}` (pública)
    #[inline]
    pub fn receive_inbound(&self, token: &str, body: &str) -> Call<InboundReceiptDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/flow/inbound/{token}", &[&token]).public();
        call.set_json(body);
        call
    }

    /// Troca o token do endereço do gatilho "Webhook recebido".
    ///
    /// Quem tinha o endereço antigo passa a receber `404` na hora; o sistema de
    /// fora precisa receber o novo. Serve para quando o endereço vazou junto com
    /// a configuração do remetente.
    ///
    /// Com `Idempotency-Key`, repetir o giro cuja resposta se
    /// perdeu devolve o endereço daquele giro: girar de novo invalidaria o
    /// endereço que a primeira resposta entregou e que o cliente talvez já tenha
    /// configurado no remetente.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `POST /v1/flow/flows/{id}/inbound/rotate`
    #[inline]
    pub fn rotate_inbound_endpoint(&self, id: &str) -> ops::RotateInboundEndpoint {
        ops::RotateInboundEndpoint(Call::json(
            &self.0,
            Method::POST,
            "/v1/flow/flows/{id}/inbound/rotate",
            &[&id],
        ))
    }

    /// Executa o fluxo agora sobre um registro escolhido.
    ///
    /// "Executar agora": uma volta de verdade, e os efeitos saem; a
    /// tela pede confirmação antes.
    ///
    /// Exige, além de `flow.run`, a autoridade de cada efeito do desenho em vigor
    /// : quem não pode desenhar um efeito não pode dispará-lo.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `POST /v1/flow/flows/{id}/run`
    #[inline]
    pub fn run_flow_now(&self, id: &str, body: &RunFlowBody) -> ops::RunFlowNow {
        let mut call = Call::json(&self.0, Method::POST, "/v1/flow/flows/{id}/run", &[&id]);
        call.set_json(body);
        ops::RunFlowNow(call)
    }

    /// Quantas vezes cada fluxo rodou nos últimos dias, por desfecho.
    ///
    /// Um item por fluxo visível que rodou na janela, com o desfecho e o instante
    /// da volta mais recente. Fluxo que não rodou não aparece.
    ///
    /// Rota: `GET /v1/flow/runs/stats`
    #[inline]
    pub fn run_stats(&self) -> ops::RunStats {
        ops::RunStats(Call::json(&self.0, Method::GET, "/v1/flow/runs/stats", &[]))
    }

    /// Grava onde as execuções da organização podem rodar.
    ///
    /// Passar a permitir o servidor da empresa, ou ligar o modo "local no
    /// servidor da empresa", exige um servidor da organização com sinal; ligar o
    /// modo exige também o aceite do termo (`accept_terms_version` igual a
    /// `current_terms_version`), gravado com quem e quando. Restringir e desligar
    /// nunca dependem do suporte.
    ///
    /// Rota: `PUT /v1/flow/etl/locality-policy`
    #[inline]
    pub fn set_etl_locality_policy(
        &self,
        body: &EtlLocalityPolicyBody,
    ) -> Call<EtlLocalityPolicyDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/flow/etl/locality-policy", &[]);
        call.set_json(body);
        call
    }

    /// Pede uma execução local da transformação.
    ///
    /// Só os próprios dados, com o clique de quem pede. Com o modo "local no
    /// servidor da empresa" ligado na organização, a execução roda no servidor
    /// da empresa (`locality = runner`) e a concessão do IAM sai com a
    /// permissão `flow.etl.run_local`; sem o modo, o processamento no computador
    /// ainda não existe e o pedido é recusado com `etl.local.unavailable`.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `POST /v1/flow/etl/pipelines/{id}/runs/local`
    #[inline]
    pub fn start_etl_local_run(
        &self,
        id: &str,
        body: &EtlStartLocalRunBody,
    ) -> ops::StartEtlLocalRun {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/flow/etl/pipelines/{id}/runs/local",
            &[&id],
        );
        call.set_json(body);
        ops::StartEtlLocalRun(call)
    }

    /// Pede uma execução da transformação sobre arquivos do Files ou relatórios.
    ///
    /// Um arquivo ou um relatório que terminou para cada passo que lê arquivo
    /// (`check.sources` da transformação). Cada fonte é conferida com o acesso
    /// de quem pede: o ETL não alcança arquivo nem relatório que a pessoa não
    /// abriria pela tela. Os resultados caem na pasta dessa pessoa, como
    /// arquivos privados comuns.
    ///
    /// A execução roda numa fila: a resposta é a execução em `queued`, e a tela
    /// acompanha por `GET /v1/flow/etl/runs/{id}`.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `POST /v1/flow/etl/pipelines/{id}/runs`
    #[inline]
    pub fn start_etl_run(&self, id: &str, body: &EtlStartRunBody) -> ops::StartEtlRun {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/flow/etl/pipelines/{id}/runs",
            &[&id],
        );
        call.set_json(body);
        ops::StartEtlRun(call)
    }

    /// Testa o fluxo no motor de verdade, sem nada sair.
    ///
    /// "Testar": roda o desenho com um corpo ou um registro
    /// escolhido, e funciona com o fluxo desligado.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `POST /v1/flow/flows/{id}/test`
    #[inline]
    pub fn test_flow(&self, id: &str, body: &TestFlowBody) -> ops::TestFlow {
        let mut call = Call::json(&self.0, Method::POST, "/v1/flow/flows/{id}/test", &[&id]);
        call.set_json(body);
        ops::TestFlow(call)
    }

    /// Edita uma transformação ativa, conferindo a versão lida.
    ///
    /// As execuções já pedidas seguem com a foto do desenho que tinham: editar
    /// não muda o que está na fila.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `PUT /v1/flow/etl/pipelines/{id}`
    #[inline]
    pub fn update_etl_pipeline(
        &self,
        id: &str,
        body: &EtlUpdatePipelineBody,
    ) -> Call<EtlPipelineDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/flow/etl/pipelines/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Edita uma agenda, conferindo a versão lida.
    ///
    /// Quem salva vira a dona. A próxima volta é recalculada a partir de agora;
    /// uma volta que já estava em andamento não grava por cima da edição. A
    /// versão lida é obrigatória, como na transformação: sem ela
    /// o pedido é recusado no campo, em vez de `409` em todo pedido.
    ///
    /// - `id`: Id da agenda
    ///
    /// Rota: `PUT /v1/flow/etl/schedules/{id}`
    #[inline]
    pub fn update_etl_schedule(&self, id: &str, body: &EtlScheduleBody) -> Call<EtlScheduleDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/flow/etl/schedules/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Edita parcialmente um fluxo (nome, desenho, ativação).
    ///
    /// Campo ausente fica como está: a tela do editor salva o desenho sem tocar no
    /// nome, e a de listagem ativa e desativa sem reenviar o grafo.
    ///
    /// Fluxo global (sem organização) pede também `flow.global.write`, inclusive
    /// para só ligar ou desligar; o serviço aplica, porque só ele
    /// sabe o escopo do fluxo.
    ///
    /// - `id`: Id do fluxo
    ///
    /// Rota: `PATCH /v1/flow/flows/{id}`
    #[inline]
    pub fn update_flow(&self, id: &str, body: &UpdateFlowBody) -> Call<FlowDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/flow/flows/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Confere um desenho sem gravar.
    ///
    /// Responde se o desenho compila, todos os defeitos de uma vez (com o passo
    /// de cada um) e a tabela que sai de cada passo, que é o que a tela mostra
    /// em cada ligação do editor. Desenho inválido não é erro: volta `200` com
    /// `valid = false`.
    ///
    /// Rota: `POST /v1/flow/etl/plans/validate`
    #[inline]
    pub fn validate_etl_plan(&self, body: &EtlValidateBody) -> Call<EtlPlanCheckDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/flow/etl/plans/validate", &[]);
        call.set_json(body);
        call
    }
}
