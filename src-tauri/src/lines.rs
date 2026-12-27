use tokio::io::{AsyncBufRead, AsyncBufReadExt};

pub async fn next(reader: &mut (impl AsyncBufRead + Unpin)) -> Option<String> {
    let mut line = Vec::new();
    match reader.read_until(b'\n', &mut line).await {
        Ok(length) if length > 0 => Some(String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).into()),
        _ => None,
    }
}
