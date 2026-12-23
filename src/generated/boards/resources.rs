//! Rotas do módulo `boards`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    BoardsBoardDetail, BoardsBoardUpdate, BoardsCard, BoardsCardMove, BoardsCardTransfer,
    BoardsCardType, BoardsCardTypeUpdate, BoardsCardUpdate, BoardsColumnDraft, BoardsColumnOrder,
    BoardsColumnUpdate, BoardsField, BoardsFieldUpdate, BoardsFields, BoardsMembers,
    BoardsMembersUpdate, BoardsNewBoard, BoardsNewCard, BoardsNewCardType, BoardsNewField,
    BoardsNewProcess, BoardsProcess, BoardsProcessSave, BoardsProcessSwap, BoardsProcesses,
    BoardsSettingsUpdate, BoardsTemplates, BoardsTrashReceipt, BoardsTypeFields,
    BoardsTypeFieldsUpdate, TrashKindName,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `boards`. Acesso: `fz.boards()`.
#[derive(Debug, Clone)]
pub struct Boards(pub(crate) Ferrazio);

impl Boards {
    /// `POST /v1/boards/{id}/archive`: arquiva o quadro.
    ///
    /// Arquivar é estado, não remoção: o quadro sai da lista padrão e fica só de
    /// leitura, com tudo dentro.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `POST /v1/boards/{id}/archive`
    #[inline]
    pub fn archive_board(&self, id: &str) -> Call<BoardsBoardDetail> {
        Call::json(&self.0, Method::POST, "/v1/boards/{id}/archive", &[&id])
    }

    /// `GET /v1/boards/cards/{card_id}/history`: o histórico do cartão.
    ///
    /// Quem fez, quando, de que coluna e quadro para qual, e o que mudou.
    ///
    /// - `card_id`: Id do cartão
    ///
    /// Rota: `GET /v1/boards/cards/{card_id}/history`
    #[inline]
    pub fn card_history(&self, card_id: &str) -> ops::CardHistory {
        ops::CardHistory(Call::json(
            &self.0,
            Method::GET,
            "/v1/boards/cards/{card_id}/history",
            &[&card_id],
        ))
    }

    /// `POST /v1/boards`: cria um quadro a partir de um modelo.
    ///
    /// Quem cria vira `admin` do quadro. A unidade é obrigatória e precisa estar
    /// no alcance de quem cria. A `Idempotency-Key` protege a repetição depois
    /// do 503 do prazo.
    ///
    /// Rota: `POST /v1/boards`
    #[inline]
    pub fn create_board(&self, body: &BoardsNewBoard) -> ops::CreateBoard {
        let mut call = Call::json(&self.0, Method::POST, "/v1/boards", &[]);
        call.set_json(body);
        ops::CreateBoard(call)
    }

    /// `POST /v1/boards/{id}/cards`: cartão novo.
    ///
    /// Sem coluna, entra na primeira aberta; sem tipo, recebe o padrão do quadro.
    /// A `Idempotency-Key` protege a repetição depois do 503 do prazo.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `POST /v1/boards/{id}/cards`
    #[inline]
    pub fn create_card(&self, id: &str, body: &BoardsNewCard) -> ops::CreateCard {
        let mut call = Call::json(&self.0, Method::POST, "/v1/boards/{id}/cards", &[&id]);
        call.set_json(body);
        ops::CreateCard(call)
    }

    /// `POST /v1/boards/card-types`: tipo novo.
    ///
    /// A organização tem até 50 tipos, com nome único entre os vivos.
    ///
    /// Rota: `POST /v1/boards/card-types`
    #[inline]
    pub fn create_card_type(&self, body: &BoardsNewCardType) -> Call<BoardsCardType> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/boards/card-types", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/boards/{id}/columns`: coluna nova no fim.
    ///
    /// As regras de coluna (teto, ao menos uma aberta) são as de the platform rules.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `POST /v1/boards/{id}/columns`
    #[inline]
    pub fn create_column(&self, id: &str, body: &BoardsColumnDraft) -> Call<BoardsBoardDetail> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/boards/{id}/columns", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/boards/fields`: campo novo.
    ///
    /// O nome é único entre os campos vivos. Campo de lista exige ao menos uma
    /// opção; número pode levar unidade.
    ///
    /// Rota: `POST /v1/boards/fields`
    #[inline]
    pub fn create_field(&self, body: &BoardsNewField) -> Call<BoardsField> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/boards/fields", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/boards/processes`: processo novo, de um modelo ou copiando outro.
    ///
    /// Sem `copy_of`, o processo nasce do modelo pedido (`default` quando vazio);
    /// com ele, copia situações, status e transições do processo indicado. Nome
    /// repetido dá 409 e o teto de processos da organização dá 412.
    ///
    /// Rota: `POST /v1/boards/processes`
    #[inline]
    pub fn create_process(&self, body: &BoardsNewProcess) -> Call<BoardsProcess> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/boards/processes", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/boards/{id}`: manda o quadro para a lixeira.
    ///
    /// Vão junto as colunas e os cartões. Fica restaurável por 15 dias.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `DELETE /v1/boards/{id}`
    #[inline]
    pub fn delete_board(&self, id: &str) -> Call<BoardsTrashReceipt> {
        Call::json(&self.0, Method::DELETE, "/v1/boards/{id}", &[&id])
    }

    /// `DELETE /v1/boards/cards/{card_id}`: manda o cartão para a lixeira.
    ///
    /// Fica restaurável por 15 dias. Cartão que já está na lixeira responde `404`.
    ///
    /// - `card_id`: Id do cartão
    ///
    /// Rota: `DELETE /v1/boards/cards/{card_id}`
    #[inline]
    pub fn delete_card(&self, card_id: &str) -> Call<BoardsTrashReceipt> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/boards/cards/{card_id}",
            &[&card_id],
        )
    }

    /// `DELETE /v1/boards/card-types/{type_id}`: manda o tipo para a lixeira.
    ///
    /// Só tipo sem cartão vivo; com cartão, aposente.
    ///
    /// - `type_id`: Id do tipo
    ///
    /// Rota: `DELETE /v1/boards/card-types/{type_id}`
    #[inline]
    pub fn delete_card_type(&self, type_id: &str) -> Call<BoardsTrashReceipt> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/boards/card-types/{type_id}",
            &[&type_id],
        )
    }

    /// `DELETE /v1/boards/{id}/columns/{column_id}?to=`: apaga a coluna.
    ///
    /// Os cartões vão para a coluna `to` antes, cada um com a linha no histórico;
    /// a coluna vai para a lixeira por 15 dias.
    ///
    /// - `id`: Id do quadro
    /// - `column_id`: Id da coluna
    ///
    /// Rota: `DELETE /v1/boards/{id}/columns/{column_id}`
    #[inline]
    pub fn delete_column(&self, id: &str, column_id: &str, to: &str) -> Call<BoardsBoardDetail> {
        let mut call = Call::json(
            &self.0,
            Method::DELETE,
            "/v1/boards/{id}/columns/{column_id}",
            &[&id, &column_id],
        );
        call.set_query("to", &to);
        call
    }

    /// `DELETE /v1/boards/fields/{field_id}`: manda o campo para a lixeira.
    ///
    /// Os valores gravados nos cartões vão junto e voltam na restauração; o
    /// recibo diz até quando o campo pode ser restaurado.
    ///
    /// - `field_id`: Id do campo
    ///
    /// Rota: `DELETE /v1/boards/fields/{field_id}`
    #[inline]
    pub fn delete_field(&self, field_id: &str) -> Call<BoardsTrashReceipt> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/boards/fields/{field_id}",
            &[&field_id],
        )
    }

    /// `DELETE /v1/boards/processes/{process_id}`: apaga o processo sem uso.
    ///
    /// Apagar é definitivo: só vale para o processo que nenhum quadro usa.
    ///
    /// - `process_id`: Id do processo
    ///
    /// Rota: `DELETE /v1/boards/processes/{process_id}`
    #[inline]
    pub fn delete_process(&self, process_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/boards/processes/{process_id}",
            &[&process_id],
        )
    }

    /// `POST /v1/boards/trash/empty`: esvazia a lixeira que a pessoa vê.
    ///
    /// Item sem permissão fica e conta em `skipped`; o que foi junto com o quadro
    /// some com ele. Não tem volta.
    ///
    /// Rota: `POST /v1/boards/trash/empty`
    #[inline]
    pub fn empty_trash(&self) -> ops::EmptyTrash {
        ops::EmptyTrash(Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/trash/empty",
            &[],
        ))
    }

    /// `GET /v1/boards/{id}`: um quadro com as colunas.
    ///
    /// Quadro fora do alcance responde `404`, como se não existisse.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `GET /v1/boards/{id}`
    #[inline]
    pub fn get_board(&self, id: &str) -> Call<BoardsBoardDetail> {
        Call::json(&self.0, Method::GET, "/v1/boards/{id}", &[&id])
    }

    /// `GET /v1/boards/cards/{card_id}`: um cartão.
    ///
    /// O link do aviso abre aqui; o quadro do cartão decide quem vê.
    ///
    /// - `card_id`: Id do cartão
    ///
    /// Rota: `GET /v1/boards/cards/{card_id}`
    #[inline]
    pub fn get_card(&self, card_id: &str) -> Call<BoardsCard> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/boards/cards/{card_id}",
            &[&card_id],
        )
    }

    /// `GET /v1/boards/processes/{process_id}`: um processo.
    ///
    /// Devolve as situações em ordem, os status de cada uma e as transições
    /// permitidas entre status, como o editor de processos precisa.
    ///
    /// - `process_id`: Id do processo
    ///
    /// Rota: `GET /v1/boards/processes/{process_id}`
    #[inline]
    pub fn get_process(&self, process_id: &str) -> Call<BoardsProcess> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/boards/processes/{process_id}",
            &[&process_id],
        )
    }

    /// `GET /v1/boards`: os quadros que a pessoa vê.
    ///
    /// O escopo de `boards.board.read` decide: `all` vê todos da organização,
    /// `team` os das áreas ao alcance e os seus, `own` só os seus. Quadro privado
    /// exige estar na lista de membros.
    ///
    /// Rota: `GET /v1/boards`
    #[inline]
    pub fn list_boards(&self) -> ops::ListBoards {
        ops::ListBoards(Call::json(&self.0, Method::GET, "/v1/boards", &[]))
    }

    /// `GET /v1/boards/{id}/cards`: página de cartões.
    ///
    /// O Kanban lê coluna por coluna com `column_id`; sem ele, o quadro inteiro.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `GET /v1/boards/{id}/cards`
    #[inline]
    pub fn list_cards(&self, id: &str) -> ops::ListCards {
        ops::ListCards(Call::json(
            &self.0,
            Method::GET,
            "/v1/boards/{id}/cards",
            &[&id],
        ))
    }

    /// `GET /v1/boards/card-types`: os tipos de cartão da organização.
    ///
    /// Na primeira leitura a organização ganha Tarefa, Bug, História e Épico.
    ///
    /// Rota: `GET /v1/boards/card-types`
    #[inline]
    pub fn list_card_types(&self) -> ops::ListCardTypes {
        ops::ListCardTypes(Call::json(
            &self.0,
            Method::GET,
            "/v1/boards/card-types",
            &[],
        ))
    }

    /// `GET /v1/boards/fields`: os campos personalizados da organização.
    ///
    /// Lista os campos vivos, em ordem, com tipo, unidade e opções. Os que estão
    /// na lixeira ficam de fora.
    ///
    /// Rota: `GET /v1/boards/fields`
    #[inline]
    pub fn list_fields(&self) -> Call<BoardsFields> {
        Call::json(&self.0, Method::GET, "/v1/boards/fields", &[])
    }

    /// `GET /v1/boards/{id}/members`: os membros do quadro.
    ///
    /// No quadro privado, só eles veem o quadro; o papel diz o que cada um faz.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `GET /v1/boards/{id}/members`
    #[inline]
    pub fn list_members(&self, id: &str) -> Call<BoardsMembers> {
        Call::json(&self.0, Method::GET, "/v1/boards/{id}/members", &[&id])
    }

    /// `GET /v1/boards/processes`: os processos da organização.
    ///
    /// A organização nasce com o processo "Padrão" (Aberto, Priorizado, Em
    /// progresso, Bloqueado e Finalizado), semeado na primeira leitura.
    ///
    /// Rota: `GET /v1/boards/processes`
    #[inline]
    pub fn list_processes(&self) -> Call<BoardsProcesses> {
        Call::json(&self.0, Method::GET, "/v1/boards/processes", &[])
    }

    /// `GET /v1/boards/templates`: os modelos de quadro.
    ///
    /// Catálogo fixo no código: cada modelo diz as colunas com que o quadro nasce.
    ///
    /// Rota: `GET /v1/boards/templates`
    #[inline]
    pub fn list_templates(&self) -> Call<BoardsTemplates> {
        Call::json(&self.0, Method::GET, "/v1/boards/templates", &[])
    }

    /// `GET /v1/boards/trash`: a lixeira dos quadros.
    ///
    /// Só o que a pessoa vê, pelo mesmo escopo de `boards.board.read`: os quadros
    /// no alcance dela e o que estava dentro deles.
    ///
    /// Rota: `GET /v1/boards/trash`
    #[inline]
    pub fn list_trash(&self) -> ops::ListTrash {
        ops::ListTrash(Call::json(&self.0, Method::GET, "/v1/boards/trash", &[]))
    }

    /// `GET /v1/boards/card-types/fields`: os campos de cada tipo de cartão.
    ///
    /// Para cada tipo, os campos que ele mostra, em ordem, e quais deles são
    /// obrigatórios.
    ///
    /// Rota: `GET /v1/boards/card-types/fields`
    #[inline]
    pub fn list_type_fields(&self) -> Call<BoardsTypeFields> {
        Call::json(&self.0, Method::GET, "/v1/boards/card-types/fields", &[])
    }

    /// `POST /v1/boards/cards/{card_id}/move`: move dentro do quadro.
    ///
    /// Trocar de coluna gera `boards.card.moved`; reordenar na mesma coluna, não.
    /// Mover um cartão que já está na lixeira responde o cartão sem mudar nada.
    ///
    /// - `card_id`: Id do cartão
    ///
    /// Rota: `POST /v1/boards/cards/{card_id}/move`
    #[inline]
    pub fn move_card(&self, card_id: &str, body: &BoardsCardMove) -> Call<BoardsCard> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/cards/{card_id}/move",
            &[&card_id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/boards/trash/{kind}/{id}`: apaga de vez um item da lixeira.
    ///
    /// Mesma permissão do restaurar: `admin` no quadro e na coluna, quem grava
    /// cartão no cartão, `boards.type.manage` no tipo e no campo. O quadro leva
    /// junto colunas e cartões dele. Não tem volta.
    ///
    /// - `kind`: O que é: `board`, `column`, `card`, `card_type` ou `field`
    /// - `id`: Id do item
    ///
    /// Rota: `DELETE /v1/boards/trash/{kind}/{id}`
    #[inline]
    pub fn purge_trash_item(&self, kind: TrashKindName, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/boards/trash/{kind}/{id}",
            &[&kind, &id],
        )
    }

    /// `PUT /v1/boards/{id}/columns/order`: a ordem das colunas.
    ///
    /// Manda todas as colunas vivas, cada uma uma vez.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `PUT /v1/boards/{id}/columns/order`
    #[inline]
    pub fn reorder_columns(&self, id: &str, body: &BoardsColumnOrder) -> Call<BoardsBoardDetail> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/boards/{id}/columns/order",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/boards/{id}/restore`: tira o quadro da lixeira.
    ///
    /// Volta com as colunas e os cartões que foram junto com ele; o que já estava
    /// na lixeira antes continua lá.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `POST /v1/boards/{id}/restore`
    #[inline]
    pub fn restore_board(&self, id: &str) -> Call<BoardsBoardDetail> {
        Call::json(&self.0, Method::POST, "/v1/boards/{id}/restore", &[&id])
    }

    /// `POST /v1/boards/cards/{card_id}/restore`: tira o cartão da lixeira.
    ///
    /// Volta no fim da coluna em que estava ou, se ela não existe mais, na
    /// primeira aberta.
    ///
    /// - `card_id`: Id do cartão
    ///
    /// Rota: `POST /v1/boards/cards/{card_id}/restore`
    #[inline]
    pub fn restore_card(&self, card_id: &str) -> Call<BoardsCard> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/cards/{card_id}/restore",
            &[&card_id],
        )
    }

    /// `POST /v1/boards/card-types/{type_id}/restore`: o tipo de volta.
    ///
    /// Volta com o mesmo nome, desde que nenhum tipo vivo o tenha tomado.
    ///
    /// - `type_id`: Id do tipo
    ///
    /// Rota: `POST /v1/boards/card-types/{type_id}/restore`
    #[inline]
    pub fn restore_card_type(&self, type_id: &str) -> Call<BoardsCardType> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/card-types/{type_id}/restore",
            &[&type_id],
        )
    }

    /// `POST /v1/boards/{id}/columns/{column_id}/restore`: a coluna de volta.
    ///
    /// Volta vazia e no fim da ordem: os cartões dela já foram para outra coluna.
    ///
    /// - `id`: Id do quadro
    /// - `column_id`: Id da coluna
    ///
    /// Rota: `POST /v1/boards/{id}/columns/{column_id}/restore`
    #[inline]
    pub fn restore_column(&self, id: &str, column_id: &str) -> Call<BoardsBoardDetail> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/{id}/columns/{column_id}/restore",
            &[&id, &column_id],
        )
    }

    /// `POST /v1/boards/fields/{field_id}/restore`: o campo de volta, com os valores.
    ///
    /// Falha com 409 quando outro campo vivo já usa o mesmo nome; renomeie o
    /// outro antes de restaurar.
    ///
    /// - `field_id`: Id do campo
    ///
    /// Rota: `POST /v1/boards/fields/{field_id}/restore`
    #[inline]
    pub fn restore_field(&self, field_id: &str) -> Call<BoardsField> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/fields/{field_id}/restore",
            &[&field_id],
        )
    }

    /// `PUT /v1/boards/processes/{process_id}`: salva o processo inteiro.
    ///
    /// Situações, status, motivos, campos obrigatórios e transições vão juntos.
    /// As colunas de todo quadro do processo acompanham na mesma transação; o
    /// status apagado com cartão pede `destinations`.
    ///
    /// - `process_id`: Id do processo
    ///
    /// Rota: `PUT /v1/boards/processes/{process_id}`
    #[inline]
    pub fn save_process(&self, process_id: &str, body: &BoardsProcessSave) -> Call<BoardsProcess> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/boards/processes/{process_id}",
            &[&process_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/boards/processes/{process_id}/default`: torna o processo o padrão.
    ///
    /// O processo padrão é o que um quadro novo recebe quando ninguém escolhe
    /// outro. Só um por organização: o anterior deixa de ser padrão.
    ///
    /// - `process_id`: Id do processo
    ///
    /// Rota: `POST /v1/boards/processes/{process_id}/default`
    #[inline]
    pub fn set_default_process(&self, process_id: &str) -> Call<BoardsProcess> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/processes/{process_id}/default",
            &[&process_id],
        )
    }

    /// `PUT /v1/boards/{id}/members`: troca a lista de membros inteira.
    ///
    /// Precisa sobrar ao menos um `admin`. Pessoa inativa ou de outra organização
    /// é recusada.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `PUT /v1/boards/{id}/members`
    #[inline]
    pub fn set_members(&self, id: &str, body: &BoardsMembersUpdate) -> Call<BoardsMembers> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/boards/{id}/members", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/boards/card-types/{type_id}/fields`: troca os campos do tipo.
    ///
    /// Substitui a lista inteira: campo que não vier deixa de aparecer no tipo,
    /// mas o valor gravado nos cartões continua guardado.
    ///
    /// - `type_id`: Id do tipo
    ///
    /// Rota: `PUT /v1/boards/card-types/{type_id}/fields`
    #[inline]
    pub fn set_type_fields(
        &self,
        type_id: &str,
        body: &BoardsTypeFieldsUpdate,
    ) -> Call<BoardsTypeFields> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/boards/card-types/{type_id}/fields",
            &[&type_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/boards/{id}/process`: troca o processo do quadro.
    ///
    /// Os cartões seguem o mapa; o que faltar vai para o status de mesmo nome, e
    /// o resto para o primeiro status aberto. Cada cartão movido ganha histórico.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `PUT /v1/boards/{id}/process`
    #[inline]
    pub fn swap_process(&self, id: &str, body: &BoardsProcessSwap) -> Call<BoardsBoardDetail> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/boards/{id}/process", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/boards/cards/{card_id}/transfer`: leva para outro quadro.
    ///
    /// Mesmo id, mesmo número e mesmo histórico. Precisa mover no quadro de
    /// origem e escrever no de destino.
    ///
    /// - `card_id`: Id do cartão
    ///
    /// Rota: `POST /v1/boards/cards/{card_id}/transfer`
    #[inline]
    pub fn transfer_card(&self, card_id: &str, body: &BoardsCardTransfer) -> Call<BoardsCard> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/boards/cards/{card_id}/transfer",
            &[&card_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/boards/{id}/unarchive`: desarquiva o quadro.
    ///
    /// O quadro volta à lista padrão e aceita mudança de novo.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `POST /v1/boards/{id}/unarchive`
    #[inline]
    pub fn unarchive_board(&self, id: &str) -> Call<BoardsBoardDetail> {
        Call::json(&self.0, Method::POST, "/v1/boards/{id}/unarchive", &[&id])
    }

    /// `PATCH /v1/boards/{id}`: nome, descrição, visibilidade, unidade e tipos.
    ///
    /// Mudar a unidade leva junto os cartões que estavam na unidade antiga.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `PATCH /v1/boards/{id}`
    #[inline]
    pub fn update_board(&self, id: &str, body: &BoardsBoardUpdate) -> Call<BoardsBoardDetail> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/boards/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/boards/cards/{card_id}`: título, descrição, tipo, prazo e responsáveis.
    ///
    /// Cada campo mudado vira uma linha no histórico do cartão.
    ///
    /// - `card_id`: Id do cartão
    ///
    /// Rota: `PATCH /v1/boards/cards/{card_id}`
    #[inline]
    pub fn update_card(&self, card_id: &str, body: &BoardsCardUpdate) -> Call<BoardsCard> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/boards/cards/{card_id}",
            &[&card_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/boards/card-types/{type_id}`: nome, cor, ícone, ordem e aposentadoria.
    ///
    /// Aposentado some da escolha no cartão novo; os cartões que já têm o tipo
    /// continuam com ele.
    ///
    /// - `type_id`: Id do tipo
    ///
    /// Rota: `PATCH /v1/boards/card-types/{type_id}`
    #[inline]
    pub fn update_card_type(
        &self,
        type_id: &str,
        body: &BoardsCardTypeUpdate,
    ) -> Call<BoardsCardType> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/boards/card-types/{type_id}",
            &[&type_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/boards/{id}/columns/{column_id}`: nome, tipo, cor e limite.
    ///
    /// Só muda o que vier: o campo ausente fica como está. No quadro com
    /// processo, nome, tipo e cor são do processo e só aceitam o valor atual.
    ///
    /// - `id`: Id do quadro
    /// - `column_id`: Id da coluna
    ///
    /// Rota: `PATCH /v1/boards/{id}/columns/{column_id}`
    #[inline]
    pub fn update_column(
        &self,
        id: &str,
        column_id: &str,
        body: &BoardsColumnUpdate,
    ) -> Call<BoardsBoardDetail> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/boards/{id}/columns/{column_id}",
            &[&id, &column_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/boards/fields/{field_id}`: nome, unidade, descrição, opções e ordem.
    ///
    /// Só muda o que vier: o campo ausente fica como está. O tipo e a chave não mudam depois de criado: para outro tipo, crie outro
    /// campo. Nome repetido dá 409.
    ///
    /// - `field_id`: Id do campo
    ///
    /// Rota: `PATCH /v1/boards/fields/{field_id}`
    #[inline]
    pub fn update_field(&self, field_id: &str, body: &BoardsFieldUpdate) -> Call<BoardsField> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/boards/fields/{field_id}",
            &[&field_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/boards/{id}/settings`: raias e regra de arquivamento.
    ///
    /// Define por onde o quadro divide as raias (nenhuma, responsável, tipo de
    /// cartão ou opção de um campo de seleção) e em quantos dias (1 a 365) um
    /// cartão fechado sai do quadro.
    ///
    /// - `id`: Id do quadro
    ///
    /// Rota: `PATCH /v1/boards/{id}/settings`
    #[inline]
    pub fn update_settings(
        &self,
        id: &str,
        body: &BoardsSettingsUpdate,
    ) -> Call<BoardsBoardDetail> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/boards/{id}/settings", &[&id]);
        call.set_json(body);
        call
    }
}
