# Segurança

## Como relatar uma vulnerabilidade

Não abra issue pública. Use o relato privado do GitHub: aba **Security** deste
repositório, botão **Report a vulnerability**. Descreva o impacto, os passos para
reproduzir e a versão do SDK.

Respondemos o recebimento em até 3 dias úteis e combinamos com você a data de
divulgação depois da correção.

## Versões cobertas

Só a versão mais recente da série principal recebe correções de segurança.

## O que o SDK faz para proteger você

- **Credenciais só por TLS.** `base_url` precisa ser `https`. `http` só é aceito em
  loopback e em endereço de rede privada (desenvolvimento local), ou com
  `allow_insecure_http` explícito. Redirecionamento nunca é seguido.
- **Segredo fora de erro e de log.** `Debug` esconde a credencial do cliente e os
  campos `Secret`. O erro da API guarda status, corpo e cabeçalhos da resposta,
  nunca os cabeçalhos da requisição.
- **Variável de ambiente só quando você pede**, com `from_env()` ou `.env()`: num
  processo que atende várias contas, a do host não vaza para todas.
- **Webhooks e eventos de aplicativo** são verificados com Ed25519 sobre o corpo
  cru, com tolerância de 5 minutos no horário. Descarte repetidos pelo `event_id`.
- **Sem código `unsafe`** neste pacote.

## O que fica com você

- Guarde a chave de API, o token de sessão e o refresh token OAuth num cofre, nunca
  no código nem no repositório.
- O refresh token OAuth gira a cada uso: grave o par novo antes de usar o token de
  acesso, e trate `ApiErrorKind::AppInstallationRevoked` pedindo para reconectar.
