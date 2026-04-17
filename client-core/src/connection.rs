use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

pub struct Connection {
    reader: BufReader<TcpStream>,
    writer: Arc<Mutex<TcpStream>>,
}

impl Connection {
    pub fn new(addr: &str) -> std::io::Result<Self> {
        let stream = TcpStream::connect(addr)?;
        stream.set_nonblocking(false)?;

        let reader_stream = stream.try_clone()?;
        let writer = Arc::new(Mutex::new(stream));
        let reader = BufReader::new(reader_stream);

        Ok(Self { reader, writer })
    }

    pub fn read_line(&mut self) -> std::io::Result<String> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Server disconnected",
            )),
            Ok(_) => Ok(trim_line(&line)),
            Err(e) => Err(e),
        }
    }

    pub fn read_line_nonblocking(&mut self) -> std::io::Result<Option<String>> {
        self.reader.get_ref().set_nonblocking(true)?;
        let mut line = String::new();

        let result = match self.reader.read_line(&mut line) {
            Ok(0) => Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Server disconnected",
            )),
            Ok(_) => Ok(Some(trim_line(&line))),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(e),
        };

        self.reader.get_ref().set_nonblocking(false)?;
        result
    }

    pub fn send_command(&self, command: &str) -> std::io::Result<()> {
        let mut stream = self
            .writer
            .lock()
            .map_err(|_| std::io::Error::other("Connection lock poisoned"))?;
        writeln!(stream, "{command}")?;
        stream.flush()?;
        Ok(())
    }
}

fn trim_line(line: &str) -> String {
    line.trim_end_matches(['\r', '\n']).to_string()
}
