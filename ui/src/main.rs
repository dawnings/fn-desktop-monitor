use fn_shell::*;
use slint::{ComponentHandle, Image, Model, SharedPixelBuffer, VecModel};
use std::{
    cell::RefCell,
    io::{Read, Write},
    process::{Child, Command, Stdio},
    rc::Rc,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
slint::slint! {
 export struct Tile { title:string, frame:image, online:bool }
 export component Wall inherits Window{
  default-font-family:"Noto Sans CJK SC";
  background:#09101c;
  in property <[Tile]> tiles;
  in property <int> cols;
  in property <int> rows;
  in property <int> focus-index;
  in property <string> info;
  in property <bool> zoom;
  if !zoom: Text{x:44px;y:28px;text:"肥牛监控";color:white;font-size:40px;font-weight:700;}
  if !zoom: Text{x:270px;y:39px;text:root.info;color:#93ccff;font-size:27px;}
  for t[i] in tiles: Rectangle{
   property <length> cw:root.zoom?root.width:(root.width - 72px)/root.cols;
   property <length> ch:root.zoom?root.height:(root.height - 176px)/root.rows;
   x:root.zoom?0px:42px+mod(i,root.cols)*cw;
   y:root.zoom?0px:102px+floor(i/root.cols)*ch;
   width:root.zoom?cw:cw - 12px;height:root.zoom?ch:ch - 12px;
   background:#142235;border-radius:root.zoom?0px:16px;clip:true;
   if t.online: Image{source:t.frame;image-fit:contain;}
   if !t.online: Text{text:t.title==""?"未配置":"离线 · 正在重连";color:#93a6bf;font-size:26px;horizontal-alignment:center;}
   if t.title!="": Rectangle{x:15px;y:15px;width:min(parent.width - 30px,label.preferred-width + 55px);height:46px;background:#071222cf;border-radius:23px;
    Rectangle{x:17px;y:17px;width:12px;height:12px;border-radius:6px;background:t.online?#49e1ab:#fbb55d;}
    label:=Text{x:39px;width:parent.width - 52px;text:t.title;color:white;font-size:23px;overflow:elide;}
   }
   if i==root.focus-index && !root.zoom: Rectangle{border-width:5px;border-color:#83d4ff;border-radius:16px;}
  }
  if !zoom: Text{x:44px;y:root.height - 60px;text:"方向键  移动      确定  放大      顶行按上  暂停或恢复轮巡      返回  退出";color:#b5c8de;font-size:25px;}
 }
}
struct Feed {
    url: String,
    child: Option<Child>,
    latest: Arc<Mutex<Option<Vec<u8>>>>,
    last: Instant,
    w: u32,
    h: u32,
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.stop()
    }
}
impl Feed {
    fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
    fn start(&mut self) -> Result<()> {
        self.last = Instant::now();
        let mut c = Command::new(std::env::current_exe()?.with_file_name("decode"))
            .env_clear()
            .args([self.w.to_string(), self.h.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut pipe = c.stdout.take().unwrap();
        let mut input = c.stdin.take().unwrap();
        self.child = Some(c);
        input.write_all(self.url.as_bytes())?;
        self.latest = Arc::default();
        let latest = self.latest.clone();
        let n = (self.w * self.h * 3) as usize;
        std::thread::spawn(move || {
            loop {
                let mut bytes = vec![0; n];
                if pipe.read_exact(&mut bytes).is_err() {
                    break;
                }
                *latest.lock().unwrap() = Some(bytes);
            }
        });
        Ok(())
    }
}
struct State {
    cfg: Value,
    groups: Vec<String>,
    group: usize,
    pos: usize,
    zoom: bool,
    paused: bool,
    since: Instant,
    feeds: Vec<Feed>,
    model: Rc<VecModel<Tile>>,
}
impl State {
    fn layout(&self) -> usize {
        self.cfg["layout"].as_u64().unwrap_or(4) as usize
    }
    fn cols(&self) -> usize {
        match self.layout() {
            1 => 1,
            4 => 2,
            6 | 9 => 3,
            _ => 4,
        }
    }
    fn reset(&mut self, ui: &Wall) {
        self.since = Instant::now();
        self.feeds.clear();
        self.model.set_vec(vec![]);
        let n = if self.zoom { 1 } else { self.layout() };
        let cols = if self.zoom { 1 } else { self.cols() };
        ui.set_zoom(self.zoom);
        ui.set_cols(cols as i32);
        ui.set_rows((n / cols) as i32);
        for i in 0..n {
            let slot = if self.zoom { self.pos } else { i } + 1;
            let row = self.cfg["cameras"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["group"] == self.groups[self.group] && v["slot"] == slot)
                .unwrap_or(&Value::Null);
            let sub = text(row, "sub");
            let url = if n == 1 || sub.is_empty() {
                text(row, "main")
            } else {
                sub
            };
            let w = if n == 1 {
                1280
            } else if n <= 6 {
                640
            } else {
                384
            };
            self.model.push(Tile {
                title: text(row, "name").into(),
                ..Default::default()
            });
            self.feeds.push(Feed {
                url: url.into(),
                latest: Arc::default(),
                child: None,
                last: Instant::now() - Duration::from_secs(10),
                w,
                h: w * 9 / 16,
            });
        }
        self.labels(ui)
    }
    fn labels(&self, ui: &Wall) {
        ui.set_focus_index(if self.zoom { 0 } else { self.pos as i32 });
        let seconds = self.cfg["seconds"].as_u64().unwrap_or(0);
        let status = if self.groups.len() < 2 || seconds == 0 {
            "固定显示".into()
        } else if self.paused {
            "轮巡已暂停".into()
        } else {
            format!("轮巡  {} 秒", seconds)
        };
        ui.set_info(
            format!(
                "{}    /    {} 分屏    ·    {}",
                self.groups[self.group],
                self.layout(),
                status
            )
            .into(),
        )
    }
    fn tick(&mut self, ui: &Wall) {
        let secs = self.cfg["seconds"].as_u64().unwrap_or(0);
        if !self.zoom
            && !self.paused
            && self.groups.len() > 1
            && secs > 0
            && self.since.elapsed().as_secs() >= secs
        {
            self.group = (self.group + 1) % self.groups.len();
            self.reset(ui)
        }
        for (i, f) in self.feeds.iter_mut().enumerate() {
            if f.url.is_empty() {
                continue;
            }
            let bytes = f.latest.lock().unwrap().take();
            if let Some(buf) = bytes {
                f.last = Instant::now();
                let mut tile = self.model.row_data(i).unwrap();
                tile.online = true;
                tile.frame = Image::from_rgb8(SharedPixelBuffer::clone_from_slice(&buf, f.w, f.h));
                self.model.set_row_data(i, tile)
            } else if f.last.elapsed().as_secs() >= 6 {
                f.stop();
                let mut tile = self.model.row_data(i).unwrap();
                tile.online = false;
                tile.frame = Image::default();
                self.model.set_row_data(i, tile);
                let _ = f.start();
            }
        }
    }
}
fn main() -> Result<()> {
    let _ = input()?;
    let path = std::path::PathBuf::from(std::env::var_os("TRIM_PKGVAR").ok_or("var")?)
        .join("cameras.json");
    let cfg: Value = if path.exists() {
        serde_json::from_slice(&std::fs::read(path)?)?
    } else {
        json!({"cameras":[]})
    };
    let mut groups = vec![];
    for c in cfg["cameras"].as_array().unwrap() {
        let g = text(c, "group").to_owned();
        if !groups.contains(&g) {
            groups.push(g)
        }
    }
    if groups.is_empty() {
        groups.push("请在管理页添加视频源".into())
    }
    let ui = Wall::new()?;
    let model = Rc::new(VecModel::default());
    ui.set_tiles(model.clone().into());
    let state = Rc::new(RefCell::new(State {
        cfg,
        groups,
        group: 0,
        pos: 0,
        zoom: false,
        paused: false,
        since: Instant::now(),
        feeds: vec![],
        model,
    }));
    state.borrow_mut().reset(&ui);
    let timer = slint::Timer::default();
    let s = state.clone();
    let weak = ui.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(67),
        move || {
            if let Some(ui) = weak.upgrade() {
                s.borrow_mut().tick(&ui)
            }
        },
    );
    drive(ui, move |ui, k| {
        let mut s = state.borrow_mut();
        let cols = s.cols();
        let n = s.layout();
        match k.as_str() {
            Some("Back") if !s.zoom => {
                request(json!({"op":"exit"}))?;
                return Ok(false);
            }
            Some("Back") => {
                s.zoom = false;
                s.reset(ui)
            }
            _ if s.zoom => {}
            Some("Select") if !s.feeds[s.pos].url.is_empty() => {
                s.zoom = true;
                s.reset(ui)
            }
            Some("Left") if s.pos > 0 => s.pos -= 1,
            Some("Right") if s.pos + 1 < n => s.pos += 1,
            Some("Up") if s.pos < cols => {
                s.paused = !s.paused;
                s.since = Instant::now()
            }
            Some("Up") => s.pos -= cols,
            Some("Down") if s.pos + cols < n => s.pos += cols,
            _ => {}
        }
        s.labels(ui);
        request(json!({"op":"ready"}))?;
        Ok(true)
    })
}
