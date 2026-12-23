//! Rotas do módulo `shipping`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    CarrierAuthorizationDto, CarrierDto, CarriersDto, CompleteCarrierAuthorizationBody,
    CreateRateTableBody, DeleteRateTableDto, DisconnectCarrierDto, QuoteDto, QuoteOptionDto,
    QuoteShipmentBody, RateTableDto, ReplaceRateBandsBody, UpdateRateTableBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `shipping`. Acesso: `fz.shipping()`.
#[derive(Debug, Clone)]
pub struct Shipping(pub(crate) Ferrazio);

impl Shipping {
    /// Rotas de `shipping.carriers`.
    pub fn carriers(&self) -> Carriers {
        Carriers(self.0.clone())
    }

    /// Rotas de `shipping.quotes`.
    pub fn quotes(&self) -> Quotes {
        Quotes(self.0.clone())
    }

    /// Rotas de `shipping.rate_tables`.
    pub fn rate_tables(&self) -> RateTables {
        RateTables(self.0.clone())
    }
}

/// Rotas de `shipping.carriers`. Acesso: `fz.shipping().carriers()`.
#[derive(Debug, Clone)]
pub struct Carriers(pub(crate) Ferrazio);

impl Carriers {
    /// `POST /v1/shipping/carriers/{code}/authorize/complete` - conclui com o
    /// `code` do retorno.
    ///
    /// 🚨 O `state` é de uso único e amarrado ao tenant que começou: concluir com o
    /// `state` de outro tenant responde recusa. É o que impede alguém de ligar a
    /// própria conta de frete na loja de outra pessoa.
    ///
    /// ⚠️ **Repetível**: repetir a mesma conclusão depois de uma
    /// resposta perdida devolve a conexão que ela criou (200), sem nova troca na
    /// transportadora.
    ///
    /// - `code`: Codigo da transportadora (`melhor_envio`)
    ///
    /// Rota: `POST /v1/shipping/carriers/{code}/authorize/complete`
    #[inline]
    pub fn complete_carrier_authorization(
        &self,
        code: &str,
        body: &CompleteCarrierAuthorizationBody,
    ) -> Call<CarrierDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/shipping/carriers/{code}/authorize/complete",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/shipping/carriers/{code}` - desliga a transportadora.
    ///
    /// ⚠️ Apaga os tokens e **não** toca em cotação já congelada: o preço que o
    /// comprador viu está gravado nela. Idempotente: desligar o que já está
    /// desligado responde `disconnected: false`.
    ///
    /// - `code`: Codigo da transportadora (`melhor_envio`)
    ///
    /// Rota: `DELETE /v1/shipping/carriers/{code}`
    #[inline]
    pub fn disconnect_carrier(&self, code: &str) -> Call<DisconnectCarrierDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/shipping/carriers/{code}",
            &[&code],
        )
    }

    /// `GET /v1/shipping/carriers` - as transportadoras de terceiro e a conexão do
    /// tenant com cada uma.
    ///
    /// ⚠️ A tabela própria do lojista **não** aparece aqui: ela não se conecta, se
    /// cadastra, em `/v1/shipping/rate-tables`.
    ///
    /// Rota: `GET /v1/shipping/carriers`
    #[inline]
    pub fn list_carriers(&self) -> Call<CarriersDto> {
        Call::json(&self.0, Method::GET, "/v1/shipping/carriers", &[])
    }

    /// `POST /v1/shipping/carriers/{code}/authorize` - começa a autorização.
    ///
    /// Devolve a URL para onde o navegador deve ir. A pessoa autoriza na tela da
    /// transportadora e volta com `code` e `state` na URL de retorno.
    ///
    /// - `code`: Codigo da transportadora (`melhor_envio`)
    ///
    /// Rota: `POST /v1/shipping/carriers/{code}/authorize`
    #[inline]
    pub fn start_carrier_authorization(&self, code: &str) -> Call<CarrierAuthorizationDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/shipping/carriers/{code}/authorize",
            &[&code],
        )
    }
}

/// Rotas de `shipping.quotes`. Acesso: `fz.shipping().quotes()`.
#[derive(Debug, Clone)]
pub struct Quotes(pub(crate) Ferrazio);

impl Quotes {
    /// `POST /v1/shipping/quotes/{id}/options/{option_id}/choose` - escolhe o frete
    /// que será cobrado.
    ///
    /// ⚠️ **Idempotente**: escolher de novo a mesma opção devolve a mesma linha e
    /// não um erro, porque o cliente que perdeu a resposta vai repetir. Escolher
    /// **outra** opção troca a escolha enquanto a cotação estiver viva.
    ///
    /// 🚨 Cotação vencida responde **412**, e não 404: o preço existiu, e o
    /// comprador precisa ouvir "o prazo passou, cote de novo" - e não "isso nunca
    /// existiu", que manda o suporte procurar um registro que está lá.
    ///
    /// - `id`: ID da cotacao
    /// - `option_id`: ID da opcao escolhida
    ///
    /// Rota: `POST /v1/shipping/quotes/{id}/options/{option_id}/choose`
    #[inline]
    pub fn choose_quote_option(&self, id: &str, option_id: &str) -> Call<QuoteOptionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/shipping/quotes/{id}/options/{option_id}/choose",
            &[&id, &option_id],
        )
    }

    /// `GET /v1/shipping/quotes/{id}`.
    ///
    /// ⚠️ Ler uma cotação **vencida** é permitido, e escolher não é: o comprador
    /// precisa ver o que foi cotado para entender por que o preço mudou.
    ///
    /// - `id`: ID da cotacao (Snowflake)
    ///
    /// Rota: `GET /v1/shipping/quotes/{id}`
    #[inline]
    pub fn get_quote(&self, id: &str) -> Call<QuoteDto> {
        Call::json(&self.0, Method::GET, "/v1/shipping/quotes/{id}", &[&id])
    }

    /// `POST /v1/shipping/quotes` - pergunta a todas as transportadoras e **congela**
    /// o resultado.
    ///
    /// ⚠️ **A cotação é gravada, e o valor cobrado depois é o gravado**. Sem isso o comprador vê um preço na vitrine e paga outro no checkout,
    /// porque a transportadora mudou a tabela no meio do caminho.
    ///
    /// ⚠️ **Lista de opções vazia é `200`, e não erro**: significa que ninguém leva
    /// aquilo para aquele CEP. O motivo de cada ausência vem em `failures`.
    ///
    /// Cada chamada é uma cotação nova (não há chave de idempotência): repetir
    /// grava outra e pergunta de novo às transportadoras. O prazo da rota é
    /// `SHIPPING_QUOTE_TIMEOUT`, acima da soma da origem com o
    /// teto por transportadora, para a lenta sair em `failures` e não em 503.
    ///
    /// Rota: `POST /v1/shipping/quotes`
    #[inline]
    pub fn quote_shipment(&self, body: &QuoteShipmentBody) -> Call<QuoteDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/shipping/quotes", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `shipping.rate_tables`. Acesso: `fz.shipping().rate_tables()`.
#[derive(Debug, Clone)]
pub struct RateTables(pub(crate) Ferrazio);

impl RateTables {
    /// `POST /v1/shipping/rate-tables` - cria a tabela de frete do lojista.
    ///
    /// 🚨 A tabela própria é transportadora de **primeira classe**, e
    /// não caso degenerado: a maior parte do varejo pequeno cobra frete por faixa de
    /// CEP e peso, sem integração nenhuma com ninguém.
    ///
    /// ⚠️ **Duas faixas que cubram o mesmo par (CEP, peso) são recusadas**: o preço
    /// ficaria ambíguo, e a resposta passaria a depender da ordem em que as linhas
    /// voltaram do banco.
    ///
    /// Rota: `POST /v1/shipping/rate-tables`
    #[inline]
    pub fn create_rate_table(&self, body: &CreateRateTableBody) -> Call<RateTableDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/shipping/rate-tables", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/shipping/rate-tables/{id}`.
    ///
    /// ⚠️ Apagar leva as faixas junto, e **não** toca em cotação já congelada: o
    /// preço que o comprador viu está gravado nela. Para tirar a tabela de
    /// circulação sem apagar nada, desative-a com `PATCH`.
    ///
    /// - `id`: ID da tabela (Snowflake)
    ///
    /// Rota: `DELETE /v1/shipping/rate-tables/{id}`
    #[inline]
    pub fn delete_rate_table(&self, id: &str) -> Call<DeleteRateTableDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/shipping/rate-tables/{id}",
            &[&id],
        )
    }

    /// `GET /v1/shipping/rate-tables/{id}`.
    ///
    /// Devolve a tabela com as faixas dentro, que é como o lojista a lê e a edita:
    /// uma faixa isolada não diz nada sem as vizinhas, porque o que importa é a
    /// cobertura do par (CEP, peso) e os buracos entre elas. Tabela de outro tenant
    /// responde 404, nunca 403: quem não é dono não descobre nem que ela existe.
    ///
    /// - `id`: ID da tabela (Snowflake)
    ///
    /// Rota: `GET /v1/shipping/rate-tables/{id}`
    #[inline]
    pub fn get_rate_table(&self, id: &str) -> Call<RateTableDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/shipping/rate-tables/{id}",
            &[&id],
        )
    }

    /// `GET /v1/shipping/rate-tables` - lista as tabelas, por keyset.
    ///
    /// Sem `include_inactive`, só as ativas: a lista serve à tela de quem opera, e
    /// tabela desativada só interessa a quem a está reativando.
    ///
    /// Rota: `GET /v1/shipping/rate-tables`
    #[inline]
    pub fn list_rate_tables(&self) -> ops::RateTablesListRateTables {
        ops::RateTablesListRateTables(Call::json(
            &self.0,
            Method::GET,
            "/v1/shipping/rate-tables",
            &[],
        ))
    }

    /// `PUT /v1/shipping/rate-tables/{id}/bands` - substitui **todas** as faixas.
    ///
    /// Editar uma faixa por
    /// vez deixaria o conjunto inválido entre duas chamadas, e a cotação que caísse
    /// no meio responderia um preço ambíguo.
    ///
    /// - `id`: ID da tabela (Snowflake)
    ///
    /// Rota: `PUT /v1/shipping/rate-tables/{id}/bands`
    #[inline]
    pub fn replace_rate_bands(&self, id: &str, body: &ReplaceRateBandsBody) -> Call<RateTableDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/shipping/rate-tables/{id}/bands",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/shipping/rate-tables/{id}` - renomeia, muda a cubagem e ativa ou
    /// desativa.
    ///
    /// ⚠️ **Parcial**: campo ausente fica como está. Mandar só o
    /// `name` renomeia e não toca na cubagem nem no `is_active`.
    ///
    /// ⚠️ **As faixas não mudam por aqui**: elas se trocam em bloco, em
    /// `/bands`.
    ///
    /// ⚠️ **Desativar não apaga histórico**: cotação já congelada continua valendo,
    /// porque o preço está gravado nela.
    ///
    /// - `id`: ID da tabela (Snowflake)
    ///
    /// Rota: `PATCH /v1/shipping/rate-tables/{id}`
    #[inline]
    pub fn update_rate_table(&self, id: &str, body: &UpdateRateTableBody) -> Call<RateTableDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/shipping/rate-tables/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}
