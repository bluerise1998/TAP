use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{ReadHalf, WriteHalf};

pub async fn send_response(write_half: &mut WriteHalf<'_>, message: &str) -> bool {
    let line = message.trim_end_matches('\n');
    if line.starts_with("ERR ") {
        tracing::warn!(response = %line, "Sending protocol error response");
    } else {
        tracing::info!(response = %line, "Sending protocol response");
    }
    if let Err(e) = write_half.write_all(message.as_bytes()).await {
        tracing::error!(error = %e, "Error writing response to client");
        return false;
    }
    true
}

pub async fn read_line(line: &mut String, reader: &mut BufReader<ReadHalf<'_>>) -> bool {
    line.clear();
    match reader.read_line(line).await {
        Err(e) => {
            tracing::error!(error = %e, "Error reading line from client");
            false
        }
        Ok(0) => {
            tracing::info!("Client disconnected (EOF)");
            false
        }
        Ok(_) => {
            tracing::info!(wire_line = %line.trim_end_matches('\n'), "Received protocol line");
            true
        }
    }
}
