//! Cada tipo e cada operação da especificação, contra um servidor local.
// Gerado por scripts/generate.ts. Não edite.

#![allow(deprecated)]

#[allow(dead_code)]
mod harness;

#[cfg(feature = "ai")]
#[path = "contract/ai.rs"]
mod ai;
#[cfg(feature = "archive")]
#[path = "contract/archive.rs"]
mod archive;
#[cfg(feature = "audit")]
#[path = "contract/audit.rs"]
mod audit;
#[cfg(feature = "auth")]
#[path = "contract/auth.rs"]
mod auth;
#[cfg(feature = "billing")]
#[path = "contract/billing.rs"]
mod billing;
#[cfg(feature = "boards")]
#[path = "contract/boards.rs"]
mod boards;
#[cfg(feature = "catalog")]
#[path = "contract/catalog.rs"]
mod catalog;
#[cfg(feature = "checkout")]
#[path = "contract/checkout.rs"]
mod checkout;
#[cfg(feature = "client-reports")]
#[path = "contract/client_reports.rs"]
mod client_reports;
#[cfg(feature = "community")]
#[path = "contract/community.rs"]
mod community;
#[cfg(feature = "connect")]
#[path = "contract/connect.rs"]
mod connect;
#[cfg(feature = "entitlements")]
#[path = "contract/entitlements.rs"]
mod entitlements;
#[cfg(feature = "fiscal")]
#[path = "contract/fiscal.rs"]
mod fiscal;
#[cfg(feature = "fleet")]
#[path = "contract/fleet.rs"]
mod fleet;
#[cfg(feature = "flow")]
#[path = "contract/flow.rs"]
mod flow;
#[cfg(feature = "health")]
#[path = "contract/health.rs"]
mod health;
#[cfg(feature = "hooks")]
#[path = "contract/hooks.rs"]
mod hooks;
#[cfg(feature = "hr")]
#[path = "contract/hr.rs"]
mod hr;
#[cfg(feature = "iam")]
#[path = "contract/iam.rs"]
mod iam;
#[cfg(feature = "integrations")]
#[path = "contract/integrations.rs"]
mod integrations;
#[cfg(feature = "mailer")]
#[path = "contract/mailer.rs"]
mod mailer;
#[cfg(feature = "marketing")]
#[path = "contract/marketing.rs"]
mod marketing;
#[cfg(feature = "marketplace")]
#[path = "contract/marketplace.rs"]
mod marketplace;
#[cfg(feature = "mcp")]
#[path = "contract/mcp.rs"]
mod mcp;
#[cfg(feature = "mfa")]
#[path = "contract/mfa.rs"]
mod mfa;
#[cfg(feature = "notify")]
#[path = "contract/notify.rs"]
mod notify;
#[cfg(feature = "oauth")]
#[path = "contract/oauth.rs"]
mod oauth;
#[cfg(feature = "passkeys")]
#[path = "contract/passkeys.rs"]
mod passkeys;
#[cfg(feature = "pay")]
#[path = "contract/pay.rs"]
mod pay;
#[cfg(feature = "reports")]
#[path = "contract/reports.rs"]
mod reports;
#[cfg(feature = "sales")]
#[path = "contract/sales.rs"]
mod sales;
#[cfg(feature = "sessions")]
#[path = "contract/sessions.rs"]
mod sessions;
#[cfg(feature = "shipping")]
#[path = "contract/shipping.rs"]
mod shipping;
#[cfg(feature = "sign")]
#[path = "contract/sign.rs"]
mod sign;
#[cfg(feature = "social")]
#[path = "contract/social.rs"]
mod social;
#[cfg(feature = "stock")]
#[path = "contract/stock.rs"]
mod stock;
#[cfg(feature = "support")]
#[path = "contract/support.rs"]
mod support;
#[cfg(feature = "vault")]
#[path = "contract/vault.rs"]
mod vault;
#[cfg(feature = "vision")]
#[path = "contract/vision.rs"]
mod vision;
#[cfg(feature = "work")]
#[path = "contract/work.rs"]
mod work;
