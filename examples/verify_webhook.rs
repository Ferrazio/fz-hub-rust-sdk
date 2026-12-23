//! Confere um webhook gravado em arquivo.
//!
//! cargo run --example verify_webhook --features webhooks -- corpo.json CHAVE ASSINATURA HORARIO

use ferrazio::webhooks::WebhookHeaders;
use ferrazio::{Error, Ferrazio};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, key_id, signature, timestamp] = args.as_slice() else {
        return Err("uso: corpo.json CHAVE ASSINATURA HORARIO".into());
    };
    let headers: WebhookHeaders = [
        ("X-Ferrazio-Key-Id", key_id.as_str()),
        ("X-Ferrazio-Signature", signature),
        ("X-Ferrazio-Timestamp", timestamp),
    ]
    .into_iter()
    .collect();
    let verifier = Ferrazio::from_env()?.webhooks().verifier();
    match verifier.verify(&std::fs::read(file)?, headers).await {
        Ok(event) => println!("válido: {:?}", event.event_type),
        Err(Error::Webhook(refusal)) => println!("{refusal}"),
        Err(error) => return Err(error.into()),
    }
    Ok(())
}
