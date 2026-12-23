//! Chamadas com parâmetros opcionais do módulo `mcp`.
// Gerado por scripts/generate.ts. Não edite.

use crate::call::operation;
use serde_json::{Map, Value};

operation! {
    /// Chamada de `mcp().handle`.
    Handle -> Option<Map<String, Value>>
}
impl Handle {
    /// Versao do protocolo
    #[inline]
    pub fn mcp_protocol_version(mut self, mcp_protocol_version: &str) -> Self {
        self.0
            .set_header("mcp-protocol-version", mcp_protocol_version);
        self
    }

    /// Espelho do `method` do corpo
    #[inline]
    pub fn mcp_method(mut self, mcp_method: &str) -> Self {
        self.0.set_header("mcp-method", mcp_method);
        self
    }

    /// Espelho do nome da ferramenta
    #[inline]
    pub fn mcp_name(mut self, mcp_name: &str) -> Self {
        self.0.set_header("mcp-name", mcp_name);
        self
    }
}
