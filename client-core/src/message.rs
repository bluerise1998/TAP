#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    Ok,
    Err,
    Event,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerMessage {
    line: String,
    kind: MessageKind,
}

impl ServerMessage {
    pub fn new(line: impl Into<String>) -> Self {
        let line = line.into();
        let kind = if line.starts_with("OK") {
            MessageKind::Ok
        } else if line.starts_with("ERR") {
            MessageKind::Err
        } else if line.starts_with("EVT") {
            MessageKind::Event
        } else {
            MessageKind::Other
        };
        Self { line, kind }
    }

    pub fn line(&self) -> &str {
        &self.line
    }

    pub fn kind(&self) -> MessageKind {
        self.kind
    }
}
