use tokio::sync::broadcast;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub user: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct ChatHub {
    sender: broadcast::Sender<ChatMessage>,
}

impl ChatHub {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ChatMessage> {
        self.sender.subscribe()
    }

    pub fn send(
        &self,
        user: impl Into<String>,
        text: impl Into<String>,
    ) -> Result<usize, broadcast::error::SendError<ChatMessage>> {
        self.sender.send(ChatMessage {
            user: user.into(),
            text: text.into(),
        })
    }
}
