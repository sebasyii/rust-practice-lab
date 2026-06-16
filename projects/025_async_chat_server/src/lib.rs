use tokio::sync::broadcast;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub user: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct ChatHub {
    _sender: broadcast::Sender<ChatMessage>,
}

impl ChatHub {
    pub fn new(_capacity: usize) -> Self {
        todo!("create the broadcast channel")
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ChatMessage> {
        todo!("create a new chat receiver")
    }

    pub fn send(
        &self,
        _user: impl Into<String>,
        _text: impl Into<String>,
    ) -> Result<usize, broadcast::error::SendError<ChatMessage>> {
        todo!("broadcast a chat message")
    }
}
