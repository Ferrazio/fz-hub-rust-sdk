//! Lista os primeiros títulos a receber.
//!
//! FERRAZIO_API_KEY=fz_... cargo run --example receivables --features pay

use ferrazio::Ferrazio;

#[tokio::main]
async fn main() -> ferrazio::Result<()> {
    let fz = Ferrazio::from_env()?;
    for title in fz.pay().receivables().list().all().take(10).await? {
        println!("{} vence em {}", title.id, title.due_date);
    }
    Ok(())
}
