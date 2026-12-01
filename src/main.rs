use airboxhq::Airbox;
use airboxhq::models::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Airbox::new(std::env::var("WHATSAPP_API_KEY")?);

    let data = client
        .messages()
        .send(SendMessage {
            to: "+77011234567".into(),
            channel: "whatsapp".into(),
            kind: "text".into(),
            text: Text {
                body: "Hello! Your order #1042 is ready, and you can pick it up today until 8 pm.".into(),
            },
            ..Default::default()
        })
        .idempotency_key("order-1042")
        .await?;

    println!("{data:#?}");
    Ok(())
}
