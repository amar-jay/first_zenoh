// use first_zenoh::conf::Config;
use first_zenoh::api::{Content, CompletionRequest, Message, OpenRouter, Role};
use first_zenoh::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
		let c = Config::get();
    // 1. Initialize provider
    let provider = OpenRouter::new(&c.openrouter);

    // 2. Build request
    let req = CompletionRequest {
        model: "openrouter/hunter-alpha".to_string(),
        messages: vec![
            Message {
                role: Role::User,
                content: Content::Text("Hello, how are you?".to_string()),
            },
        ],
        temperature: Some(0.7),
    };

    // 3. Execute
    match provider.complete(req).await {
        Ok(resp) => {
            if let Some(choice) = resp.choices.first() {
							match &choice.message.content {
								Content::Text(text) => println!("Response: {}", text),
								_ => println!("Response: {:?}", choice.message.content),
							}
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }

    Ok(())
}