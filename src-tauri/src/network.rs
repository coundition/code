use reqwest::Client;
use std::time::Duration;

const PLACES: [&str; 2] = ["https://gamesdb.gog.com/", "https://account-public-service-prod03.ol.epicgames.com/"];
const LIMIT: Duration = Duration::from_secs(5);
const TRIES: usize = 2;

pub async fn is_online() -> bool {
    answers(PLACES).await
}

async fn answers(places: [&str; 2]) -> bool {
    let Ok(client) = Client::builder().timeout(LIMIT).redirect(reqwest::redirect::Policy::none()).build() else {
        return false;
    };
    let ask = |place: &str| {
        let request = client.head(place).send();
        async { request.await.map_err(|_| ()) }
    };
    for _ in 0..TRIES {
        let (first, second) = (ask(places[0]), ask(places[1]));
        tokio::pin!(first, second);
        let found = tokio::select! {
            Ok(_) = &mut first => true,
            Ok(_) = &mut second => true,
            else => false,
        };
        if found {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn one_answer_is_enough() {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let open = format!("http://{}/", server.local_addr().unwrap());
        let closed = "http://127.0.0.1:1/";
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = server.accept().await {
                let _ = stream.read(&mut [0; 1024]).await;
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
            }
        });
        assert!(answers([closed, &open]).await);
        assert!(answers([&open, closed]).await);
        assert!(!answers([closed, closed]).await);
    }
}
