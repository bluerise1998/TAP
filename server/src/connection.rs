use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{ReadHalf, WriteHalf};

pub async fn send_response(write_half: &mut WriteHalf<'_>, message: &str) -> bool {
    if let Err(e) = write_half.write_all(message.as_bytes()).await {
        println!("Error writing to client: {e}");
        return false;
    }
    true
}

pub async fn read_line(line: &mut String, reader: &mut BufReader<ReadHalf<'_>>) -> bool {
    line.clear();
    match reader.read_line(line).await {
        Err(e) => {
            println!("Can't read line: {e}");
            false
        }
        Ok(0) => {
            println!("Client disconnected");
            false
        }
        Ok(_) => {
            println!("{line}");
            true
        }
    }
}
