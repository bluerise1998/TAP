use crate::connection::Connection;
use crate::message::{MessageKind, ServerMessage};

pub struct ConnectInfo {
    pub greeting: ServerMessage,
    pub response: ServerMessage,
}

pub struct Session {
    connection: Connection,
}

impl Session {
    pub fn connect(addr: &str, username: &str) -> std::io::Result<(Self, ConnectInfo)> {
        let mut connection = Connection::new(addr)?;

        let greeting = ServerMessage::new(connection.read_line()?);

        connection.send_command(&format!("CONNECT {username}"))?;
        let response = ServerMessage::new(connection.read_line()?);
        if response.kind() != MessageKind::Ok {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("Connection failed: {}", response.line()),
            ));
        }

        Ok((Self { connection }, ConnectInfo { greeting, response }))
    }

    pub fn send_command(&self, command: &str) -> std::io::Result<()> {
        self.connection.send_command(command)
    }

    pub fn read_message(&mut self) -> std::io::Result<ServerMessage> {
        Ok(ServerMessage::new(self.connection.read_line()?))
    }

    pub fn read_message_nonblocking(&mut self) -> std::io::Result<Option<ServerMessage>> {
        match self.connection.read_line_nonblocking()? {
            Some(line) => Ok(Some(ServerMessage::new(line))),
            None => Ok(None),
        }
    }
}
