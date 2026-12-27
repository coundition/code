use crate::about::is_video;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::OnceCell;

#[derive(Default)]
pub struct Videos(OnceCell<u16>);

impl Videos {
    pub async fn page(&self, id: &str) -> Result<String, String> {
        if !is_video(id) {
            return Err("This video can't be opened.".into());
        }
        let port = self.0.get_or_try_init(serve).await.map_err(|e| format!("Couldn't open the video player: {e}"))?;
        Ok(format!("http://127.0.0.1:{port}/{id}"))
    }
}

async fn serve() -> std::io::Result<u16> {
    let server = TcpListener::bind("127.0.0.1:0").await?;
    let port = server.local_addr()?.port();
    tokio::spawn(async move {
        while let Ok((stream, _)) = server.accept().await {
            tokio::spawn(answer(stream));
        }
    });
    Ok(port)
}

async fn answer(mut stream: TcpStream) {
    let mut request = [0; 1024];
    let length = stream.read(&mut request).await.unwrap_or(0);
    let request = String::from_utf8_lossy(&request[..length]);
    let id = request.strip_prefix("GET /").and_then(|rest| rest.split(' ').next()).filter(|id| is_video(id));
    let (status, page) = match id {
        Some(id) => ("200 OK", player(id)),
        None => ("404 Not Found", String::new()),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nReferrer-Policy: strict-origin-when-cross-origin\r\nConnection: close\r\n\r\n",
        page.len()
    );
    let _ = stream.write_all((head + &page).as_bytes()).await;
}

fn player(id: &str) -> String {
    format!(
        "<!doctype html><title>Video</title><style>html,body,iframe{{display:block;width:100%;height:100%;margin:0;border:0;background:#000}}body{{overflow:hidden}}</style>\
         <iframe allow=\"autoplay; encrypted-media; fullscreen\" allowfullscreen src=\"https://www.youtube-nocookie.com/embed/{id}?autoplay=1&rel=0\"></iframe>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn serves_only_video_pages() {
        let videos = Videos::default();
        let page = videos.page("mJeZJO45_e0").await.unwrap();
        let answer = reqwest::get(&page).await.unwrap();
        assert_eq!(answer.headers()["referrer-policy"], "strict-origin-when-cross-origin");
        assert!(answer.text().await.unwrap().contains("youtube-nocookie.com/embed/mJeZJO45_e0?"));
        assert_eq!(reqwest::get(page.replace("mJeZJO45_e0", "x\"onload=")).await.unwrap().status(), 404);
        assert!(videos.page("../secret").await.is_err());
        assert_eq!(videos.page("mJeZJO45_e0").await.unwrap(), page);
    }
}
