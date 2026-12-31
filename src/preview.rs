use std::{
    process::Stdio,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
struct Preview {
    id: String,
    last: Instant,
    pixels: Option<String>,
}
async fn preview(id: &str) -> Option<Value> {
    static SESSION: tokio::sync::Mutex<Option<Arc<tokio::sync::Mutex<Preview>>>> =
        tokio::sync::Mutex::const_new(None);
    let mut session = SESSION.lock().await;
    if let Some(old) = session.as_ref() {
        let mut p = old.lock().await;
        if p.id == id && p.last.elapsed() < Duration::from_secs(4) {
            p.last = Instant::now();
            return Some(json!({"frame":p.pixels}));
        }
        p.id.clear()
    }
    let file = std::path::PathBuf::from(std::env::var_os("TRIM_PKGVAR")?).join("cameras.json");
    let cfg: Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    let source = cfg["cameras"].as_array()?.iter().find(|c| c["id"] == id)?;
    let url = if source["sub"] != "" {
        source["sub"].as_str()?
    } else {
        source["main"].as_str()?
    };
    let mut child =
        tokio::process::Command::new(std::env::current_exe().ok()?.with_file_name("decode"))
            .args(["320", "180"])
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .ok()?;
    child.stdin.take()?.write_all(url.as_bytes()).await.ok()?;
    let mut out = child.stdout.take()?;
    let s = Arc::new(tokio::sync::Mutex::new(Preview {
        id: id.into(),
        last: Instant::now(),
        pixels: None,
    }));
    *session = Some(s.clone());
    tokio::spawn(async move {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let mut bytes = vec![0; 320 * 180 * 3];
        let mut last = Instant::now() - Duration::from_secs(1);
        while matches!(
            tokio::time::timeout(Duration::from_secs(6), out.read_exact(&mut bytes)).await,
            Ok(Ok(_))
        ) {
            let mut p = s.lock().await;
            if p.id.is_empty() || p.last.elapsed() > Duration::from_secs(4) {
                break;
            }
            if last.elapsed().as_millis() >= 180 {
                p.pixels = Some(STANDARD.encode(&bytes));
                last = Instant::now()
            }
        }
        s.lock().await.id.clear();
        let _ = child.kill().await;
    });
    Some(json!({"frame":null}))
}
