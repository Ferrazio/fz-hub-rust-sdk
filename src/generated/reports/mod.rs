//! Módulo `reports`: tipos aqui, rotas em [`resources`].
// Gerado por scripts/generate.ts. Não edite.

pub mod ops;
pub mod resources;
mod types;

pub use super::shared::{
    DatasetColumnDto, DatasetDto, DatasetListDto, ReportsAggregation, ReportsColumnType,
};
pub use types::*;
