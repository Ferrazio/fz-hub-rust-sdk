//! Rotas do módulo `entitlements`.
// Gerado por scripts/generate.ts. Não edite.

use super::EntitlementModuleListDto;
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `entitlements`. Acesso: `fz.entitlements()`.
#[derive(Debug, Clone)]
pub struct Entitlements(pub(crate) Ferrazio);

impl Entitlements {
    /// `GET /v1/modules` - módulos pagos ativos do tenant/org da sessão. Alimenta o
    /// hub dinâmico (front mostra card ativo × cadeado por assinatura).
    ///
    /// Já resolvido pelo `resolve_entitlements` no `AuthenticatedContext`. Quando
    /// não resolvido (`None`), responde **503**: dizer ao hub que o tenant tem tudo
    /// desenharia um catálogo inteiro de cards ativos que o enforcement recusa no
    /// clique seguinte, e dizer que não tem nada acusaria de calote quem paga. O
    /// front tem tela para isto ("não foi possível confirmar os módulos
    /// contratados") e é ela que deve aparecer.
    ///
    /// Rota: `GET /v1/modules`
    #[inline]
    pub fn list_modules(&self) -> Call<EntitlementModuleListDto> {
        Call::json(&self.0, Method::GET, "/v1/modules", &[])
    }
}
