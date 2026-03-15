use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::OpenRouterConfig;
use base64::{engine::general_purpose, Engine as _};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
pub enum ImageContent {
    #[serde(rename = "text")]
    Text {
        text: String,
    },

    #[serde(rename = "image_url")]
    ImageUrl {
        image_url: ImageUrl,
    },
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ImageUrl {
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum Content {
    Text(String),
    Image(ImageContent),
}


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: Role,
    pub content: Content,
}

#[derive(Debug, Serialize, Clone)]
pub struct CompletionRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct CompletionResponse {
    pub choices: Vec<Choice>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub message: Message,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Usage {
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub total_tokens: i32,
}

#[derive(Deserialize, Serialize)]
pub struct OpenRouter {
    pub api_key: String,
		#[serde(skip)]
    client: reqwest::Client,
}

impl OpenRouter {
    pub fn new(c: &OpenRouterConfig) -> Self {
        Self {
            api_key: c.api_key.to_string(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn complete(
        &self,
        req: CompletionRequest,
    ) -> Result<CompletionResponse, reqwest::Error> {
        let response = self.client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            //TODO: OpenRouter best practice: include these headers
            .header("HTTP-Referer", "https://your-site.com") 
            .header("X-Title", "Amaros Rust Client")
            .json(&req)
            .send()
            .await?
            .error_for_status()? // Automatically handle 4xx/5xx errors
            .json::<CompletionResponse>()
            .await?;

        Ok(response)
    }

		pub fn to_image_content(message: &str, image: &str) -> Vec<ImageContent> {
		    let url = if image.starts_with("http://") || image.starts_with("https://") {
		        image.to_string()
		    } else {
		        OpenRouter::encode_image_to_base64(image)
		    };

		    vec![
		        ImageContent::Text {
		            text: message.to_string(),
		        },
		        ImageContent::ImageUrl {
		            image_url: ImageUrl { url },
		        },
		    ]
		}

		fn encode_image_to_base64(path: &str) -> String {
		    let bytes = fs::read(path).expect("failed to read image file");

		    let encoded = general_purpose::STANDARD.encode(bytes);

		    let mime = match Path::new(path)
		        .extension()
		        .and_then(|s| s.to_str())
		        .unwrap_or("")
		    {
		        "png" => "image/png",
		        "jpg" | "jpeg" => "image/jpeg",
		        "webp" => "image/webp",
		        "gif" => "image/gif",
		        _ => "application/octet-stream",
		    };

		    format!("data:{};base64,{}", mime, encoded)
		}
}