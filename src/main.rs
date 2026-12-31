#[path = "../../飞牛桌面/sdk/admin/gateway.rs"]
mod gateway;
include!("preview.rs");
mod ipc;
use serde_json::{Value, json};
use std::{collections::HashSet, fs};
fn valid(s: &str) -> bool {
    s.starts_with("rtsp://")
        && s.len() > 7
        && s.len() < 2048
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}
fn config(q: Value) -> Option<Value> {
    let dir = std::path::PathBuf::from(std::env::var_os("TRIM_PKGVAR")?);
    let file = dir.join("cameras.json");
    let mut cfg = if file.exists() {
        serde_json::from_slice(&fs::read(&file).ok()?).ok()?
    } else {
        json!({"layout":4,"seconds":15,"cameras":[]})
    };
    if q["op"] == "save" {
        let c = &q["config"];
        let layout = c["layout"].as_u64()?;
        let seconds = c["seconds"].as_u64()?;
        if !matches!(layout, 1 | 4 | 6 | 8 | 9 | 16) || !matches!(seconds, 0 | 3..=3600) {
            return None;
        }
        let mut rows = vec![];
        let mut slots = HashSet::new();
        for r in c["cameras"].as_array()? {
            let name = r["name"].as_str()?.trim();
            let group = r["group"].as_str()?.trim();
            let slot = r["slot"].as_u64()?;
            if [name, group]
                .iter()
                .any(|s| s.is_empty() || s.chars().count() > 32 || s.contains("://"))
                || slot == 0
                || slot > layout
                || !slots.insert((group, slot))
                || rows.len() >= 128
            {
                return None;
            }
            let old = cfg["cameras"]
                .as_array()?
                .iter()
                .find(|x| x["id"] == r["id"]);
            let get = |k: &str| match r[k].as_str()? {
                "" => Some(old.and_then(|o| o[k].as_str()).unwrap_or("")),
                "-" if k == "sub" => Some(""),
                v => Some(v),
            };
            let main = get("main")?;
            let sub = get("sub")?;
            if !valid(main) || (!sub.is_empty() && !valid(sub)) {
                return None;
            }
            let id = fs::read_to_string("/proc/sys/kernel/random/uuid").ok()?;
            rows.push(
                json!({"id":id.trim(),"name":name,"group":group,"slot":slot,"main":main,"sub":sub}),
            );
        }
        cfg = json!({"layout":layout,"seconds":seconds,"cameras":rows});
        let tmp = dir.join("cameras.tmp");
        fs::write(&tmp, serde_json::to_vec(&cfg).ok()?).ok()?;
        fs::rename(tmp, file).ok()?;
    } else if q["op"] != "config" {
        return None;
    }
    for row in cfg["cameras"].as_array_mut()? {
        row["hasSub"] = json!(row["sub"] != "");
        row["saved"] = json!(true);
        row.as_object_mut()?.remove("main");
        row.as_object_mut()?.remove("sub");
    }
    Some(cfg)
}
#[tokio::main]
async fn main() -> std::io::Result<()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let run = |q: Value| async move {
        if q["op"] == "admin.settings" {
            if q["data"]["id"].is_null() {
                let _lock = LOCK.lock().map_err(|_| "busy")?;
                let d = &q["data"];
                let request = if d.is_null() {
                    json!({"op":"config"})
                } else {
                    json!({"op":"save","config":d})
                };
                return config(request).ok_or("invalid");
            }
            return preview(q["data"]["id"].as_str().ok_or("invalid")?)
                .await
                .ok_or("invalid");
        }
        if q["op"] == "registration" {
            serde_json::from_str(include_str!("../registration.json")).map_err(|_| "invalid")
        } else {
            let _lock = LOCK.lock().map_err(|_| "busy")?;
            config(q).ok_or("invalid")
        }
    };
    tokio::select! {v=ipc::serve("monitor",run.clone())=>v,v=gateway::serve("monitor","肥牛监控",include_str!("../admin.js"),run)=>v}
}
