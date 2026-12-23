//! SDK oficial da API Ferrazio.
#![cfg_attr(
    all(feature = "pay", feature = "webhooks"),
    doc = "",
    doc = include_str!("../README.md")
)]
// Sem todos os módulos, parte do núcleo e dos tipos comuns fica sem uso.
#![cfg_attr(not(feature = "full"), allow(dead_code, unused_imports, unused_macros))]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod call;
mod client;
mod error;
mod generated;
pub mod oauth_app;
mod pagination;
mod types;
#[cfg(feature = "webhooks")]
pub mod webhooks;
mod wire;

pub use call::{Call, FilePart, RawResponse, RequestOptions, Upload};
pub use client::{
    AccessTokenProvider, BoxFuture, ClientBuilder, DEFAULT_BASE_URL, Ferrazio, VERSION,
};
pub use error::{ApiError, ApiErrorKind, BoxError, Error, FieldError, Result};
pub use generated::*;
pub use pagination::{ItemPage, Items, Page, Pages};
pub use types::{Nullable, Secret};

pub use bytes::Bytes;
pub use chrono::{DateTime, NaiveDate, Utc};
pub use reqwest::{Method, StatusCode};
pub use rust_decimal::Decimal;
