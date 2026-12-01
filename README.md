# Airbox Rust example

Send a WhatsApp message with [Airbox](https://github.com/airboxhq) from Rust: one call to the Airbox API, which sends WhatsApp and Instagram messages through one REST API.

## Run it

1. Get a test key: sign up at https://crm.fintelligence.kz/register/integrator. A test key sends to a simulator, so nothing reaches a real phone.
2. Put it in the environment:

   ```bash
   export WHATSAPP_API_KEY=your-test-key
   ```

3. Run:

   ```bash
   cargo run
   ```

## License

MIT
