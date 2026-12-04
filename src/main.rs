use airboxhq::Airbox;
use airboxhq::models::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Airbox::new(std::env::var("AIRBOX_API_KEY")?);

    let data = client
        .messages()
        .send_text(SendText {
            to: "+77011234567".into(),
            body: "Hello! Your order #1042 is ready, and you can pick it up today until 8 pm.".into(),
            channel: Some("whatsapp".into()),
            ..Default::default()
        })
        .idempotency_key("order-1042")
        .await?;

    println!("{data:#?}");
    Ok(())
}
