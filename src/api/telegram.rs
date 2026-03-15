use std::sync::{Arc, Mutex};

use teloxide::dispatching::update_listeners::Polling;
use teloxide::dispatching::Dispatcher;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InputFile, Message, ParseMode};
use url::Url;

/// Represents a file that can be sent to Telegram using `send_photo`.
#[derive(Clone, Debug)]
pub struct File {
    pub url: String,
    pub caption: Option<String>,
}

/// Configuration used to create a `TelegramClient`.
#[derive(Clone, Debug)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_ids: Vec<String>,
    pub parse_mode: Option<ParseMode>,
}

/// Telegram client wrapper around the Bot API.
pub struct TelegramClient {
    bot: Bot,
    chat_ids: Vec<ChatId>,
    parse_mode: Option<ParseMode>,
    listener: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

impl TelegramClient {
    /// Create a new Telegram client from a config.
    pub fn new(config: TelegramConfig) -> Self {
        let chat_ids = config
            .chat_ids
            .into_iter()
            .filter_map(|id| id.parse::<i64>().ok().map(ChatId))
            .collect::<Vec<_>>();

        Self {
            bot: Bot::new(config.bot_token),
            chat_ids,
            parse_mode: config.parse_mode,
            listener: Arc::new(Mutex::new(None)),
        }
    }

    /// Returns the configured chat IDs.
    pub fn get_chat_ids(&self) -> Vec<String> {
        self.chat_ids.iter().map(|c| c.0.to_string()).collect()
    }

    /// Adds a chat id to the configured targets if missing.
    pub fn append_chat_id(&mut self, chat_id: String) {
        if let Ok(parsed) = chat_id.parse::<i64>() {
            let chat_id = ChatId(parsed);
            if !self.chat_ids.contains(&chat_id) {
                self.chat_ids.push(chat_id);
            }
        }
    }

    /// Send a text message to a single chat.
    pub async fn send_text(&self, chat_id: &str, text: &str) -> Result<(), String> {
        let chat_id = chat_id
            .parse::<i64>()
            .map(ChatId)
            .map_err(|_| "invalid chat id".to_string())?;

        let mut req = self.bot.send_message(chat_id, text.to_string());
        if let Some(parse_mode) = self.parse_mode {
            req = req.parse_mode(parse_mode);
        }

        req.await.map(|_| ()).map_err(|e| e.to_string())
    }

    /// Send a photo to a single chat.
    pub async fn send_file(&self, chat_id: &str, file: &File) -> Result<(), String> {
        let chat_id = chat_id
            .parse::<i64>()
            .map(ChatId)
            .map_err(|_| "invalid chat id".to_string())?;

        let url = Url::parse(&file.url).map_err(|e| e.to_string())?;
        let mut req = self.bot.send_photo(chat_id, InputFile::url(url));

        if let Some(caption) = &file.caption {
            req = req.caption(caption.clone());
        }

        if let Some(parse_mode) = self.parse_mode {
            req = req.parse_mode(parse_mode);
        }

        req.await.map(|_| ()).map_err(|e| e.to_string())
    }

    /// Broadcast a text message to all configured chat IDs.
    pub async fn broadcast_text(&self, text: &str) -> Result<(), String> {
        for id in &self.chat_ids {
            self.send_text(&id.0.to_string(), text).await?;
        }
        Ok(())
    }

    /// Broadcast a file message to all configured chat IDs.
    pub async fn broadcast_file(&self, file: &File) -> Result<(), String> {
        for id in &self.chat_ids {
            self.send_file(&id.0.to_string(), file).await?;
        }
        Ok(())
    }

    /// Starts polling the Telegram Bot API for new messages.
    ///
    /// This will call `on_message(chat_id, text)` for each incoming text message.
    pub fn start_listening<F>(&self, on_message: F)
    where
        F: Fn(String, String) + Send + Sync + 'static,
    {
        let bot = self.bot.clone();
        let on_message = Arc::new(on_message);

        let handle = tokio::spawn(async move {
            let handler = Update::filter_message().branch(dptree::endpoint(move |msg: Message| {
                let on_message = Arc::clone(&on_message);
                async move {
                    if let Some(text) = msg.text() {
                        let chat_id = msg.chat.id.to_string();
                        on_message(chat_id, text.to_string());
                    }
                    Ok::<(), teloxide::RequestError>(())
                }
            }));

            let polling_bot = bot.clone();

            Dispatcher::builder(bot, handler)
                .default_handler(|_| async {})
                .build()
                .dispatch_with_listener(
                    Polling::builder(polling_bot).build(),
                    LoggingErrorHandler::with_custom_text("An error from the dispatcher"),
                )
                .await;
        });

        if let Ok(mut lock) = self.listener.lock() {
            *lock = Some(handle);
        }
    }

    /// Stops a started polling loop.
    pub fn stop_listening(&self) {
        if let Ok(mut lock) = self.listener.lock() {
            if let Some(handle) = lock.take() {
                handle.abort();
            }
        }
    }
}

