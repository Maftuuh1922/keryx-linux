use super::*;
use std::{
    io::Write,
    sync::mpsc,
    time::{Duration, Instant},
};
type Lines = Vec<(u64, String)>;
fn parse(src: &str) -> Lines {
    let mut out = vec![];
    for line in src.lines().take(4096) {
        let mut rest = line.trim();
        let mut times = vec![];
        while let Some((stamp, tail)) = rest.strip_prefix('[').and_then(|v| v.split_once(']')) {
            rest = tail;
            if let Some((m, s)) = stamp.split_once(':') {
                if let (Ok(min), Ok(sec)) = (m.parse::<u32>(), s.parse::<f64>()) {
                    if (0.0..60.0).contains(&sec) {
                        times.push(min as u64 * 60000 + (sec * 1000.).round() as u64);
                    }
                }
            }
        }
        for t in times {
            if out.len() >= 4096 {
                return out;
            }
            if !rest.trim().is_empty() {
                out.push((t, rest.trim().chars().take(100).collect()));
            }
        }
    }
    out.sort_by_key(|x| x.0);
    out
}
fn alpha(x: i32, y: i32, size: i32) -> u8 {
    let r = size as f64 / 2.;
    let dist = (x as f64 + 0.5 - r).hypot(y as f64 + 0.5 - r);
    ((r + 0.5 - dist).clamp(0., 1.) * 255.) as u8
}
extern "C" {
    fn gdk_pixbuf_add_alpha(p: P, sub: i32, r: u8, g: u8, b: u8) -> P;
    fn gdk_pixbuf_get_pixels(p: P) -> *mut u8;
    fn gdk_pixbuf_get_width(p: P) -> i32;
    fn gdk_pixbuf_get_height(p: P) -> i32;
    fn gdk_pixbuf_get_rowstride(p: P) -> i32;
}
pub unsafe fn circle(src: P) -> P {
    let p = gdk_pixbuf_add_alpha(src, 0, 0, 0, 0);
    g_object_unref(src);
    if p.is_null() {
        return NIL;
    }
    let w = gdk_pixbuf_get_width(p);
    let h = gdk_pixbuf_get_height(p);
    let stride = gdk_pixbuf_get_rowstride(p) as usize;
    let ptr = gdk_pixbuf_get_pixels(p);
    for y in 0..h {
        for x in 0..w {
            let a = ptr.add(y as usize * stride + x as usize * 4 + 3);
            *a = (*a as u16 * alpha(x, y, w.min(h)) as u16 / 255) as u8;
        }
    }
    p
}
fn online(title: &str, artist: &str) -> Lines {
    if title.is_empty() || artist.is_empty() {
        return vec![];
    }
    let result = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "-fsS",
            "--max-time",
            "7",
            "--max-filesize",
            "1048576",
            "-A",
            "KeryxLinux/0.2 (https://github.com/Maftuuh1922/keryx-linux)",
            "-G",
            "https://lrclib.net/api/search",
            "--data-urlencode",
            &format!("track_name={title}"),
            "--data-urlencode",
            &format!("artist_name={artist}"),
        ])
        .output();
    let Ok(result) = result else { return vec![] };
    if !result.status.success() {
        return vec![];
    }
    let Ok(mut child)=Command::new("/usr/bin/jq").args(["-r","--arg","song",title,"--arg","artist",artist,"first(.[] | select((.trackName|ascii_downcase)==($song|ascii_downcase) and (.artistName|ascii_downcase)==($artist|ascii_downcase)) | .syncedLyrics // empty) // empty"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn() else{return vec![]};
    if let Some(mut w) = child.stdin.take() {
        let _ = w.write_all(&result.stdout);
    }
    child
        .wait_with_output()
        .ok()
        .map(|o| parse(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}
#[derive(Default)]
pub struct Panel {
    labels: [P; 3],
    lines: Lines,
    key: String,
    rx: Option<mpsc::Receiver<Lines>>,
    position: Option<(u64, Instant)>,
    last: Option<Instant>,
    poll: Option<mpsc::Receiver<Option<u64>>>,
    index: Option<usize>,
}
impl Panel {
    pub unsafe fn mount(&mut self, b: P, track: &str, local: Option<&Path>, enabled: bool) {
        let key = format!("{track}:{local:?}:{enabled}");
        if self.key != key {
            *self = Self::default();
            self.key = key;
            if let Some(p) = local.map(|p| p.with_extension("lrc")) {
                if fs::symlink_metadata(&p).is_ok_and(|m| m.is_file() && m.len() < 512000) {
                    self.lines = parse(&fs::read_to_string(&p).unwrap_or_default());
                }
            }
            if enabled && self.lines.is_empty() {
                if let Some((name, artist)) = track.split_once(" · ") {
                    let (name, artist) = (name.to_owned(), artist.to_owned());
                    let (tx, rx) = mpsc::channel();
                    self.rx = Some(rx);
                    std::thread::spawn(move || {
                        let _ = tx.send(online(&name, &artist));
                    });
                }
            }
        }
        self.position = None;
        self.last = None;
        self.poll = None;
        self.index = None;
        let box_ = gtk_box_new(1, 4);
        class(box_, "lyrics");
        pack(b, box_);
        for i in 0..3 {
            let w = gtk_label_new(NIL.cast());
            class(w, if i == 1 { "current" } else { "verse" });
            gtk_label_set_line_wrap(w, 1);
            gtk_label_set_max_width_chars(w, 52);
            gtk_label_set_xalign(w, 0.);
            pack(box_, w);
            self.labels[i] = w;
        }
        self.status(enabled);
    }
    unsafe fn status(&self, enabled: bool) {
        let msg = if self.rx.is_some() {
            "Mencari lirik…"
        } else if !self.lines.is_empty() {
            "Menunggu posisi lagu…"
        } else if enabled {
            "Lirik sinkron tidak ditemukan"
        } else {
            "Lirik lokal tidak tersedia"
        };
        gtk_label_set_text(self.labels[1], c(msg).as_ptr());
    }
    pub unsafe fn tick(&mut self, playing: bool) {
        if self.labels[0].is_null() {
            return;
        }
        if let Some(Ok(lines)) = self.rx.as_ref().map(|rx| rx.try_recv()) {
            self.lines = lines;
            self.rx = None;
            self.status(true);
        }
        if self.lines.is_empty() {
            return;
        }
        if let Some(Ok(pos)) = self.poll.as_ref().map(|rx| rx.try_recv()) {
            self.poll = None;
            if let Some(ms) = pos {
                self.position = Some((ms, Instant::now()));
            } else if self.position.is_none() {
                self.position = Some((0, Instant::now()));
            }
        }
        if self.poll.is_none()
            && self
                .last
                .is_none_or(|t| t.elapsed() > Duration::from_secs(if playing { 5 } else { 15 }))
        {
            let (tx, rx) = mpsc::channel();
            self.poll = Some(rx);
            self.last = Some(Instant::now());
            std::thread::spawn(move || {
                let v = Command::new("playerctl")
                    .arg("position")
                    .output()
                    .ok()
                    .and_then(|o| {
                        String::from_utf8_lossy(&o.stdout)
                            .trim()
                            .parse::<f64>()
                            .ok()
                    })
                    .map(|v| (v * 1000.) as u64);
                let _ = tx.send(v);
            });
        }
        let Some((base, start)) = self.position else {
            return;
        };
        let ms = base.saturating_add(if playing {
            start.elapsed().as_millis() as u64
        } else {
            0
        });
        let i = self.lines.partition_point(|x| x.0 <= ms);
        if self.index == Some(i) {
            return;
        }
        self.index = Some(i);
        for j in 0..3 {
            let line = (i + j)
                .checked_sub(2)
                .and_then(|k| self.lines.get(k))
                .map(|x| x.1.as_str())
                .unwrap_or(if j == 1 { "♪" } else { "" });
            gtk_label_set_text(self.labels[j], c(line).as_ptr());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires network, curl and jq"]
    fn live_lrclib() {
        assert!(!online("Yellow", "Coldplay").is_empty());
    }
    #[test]
    fn sync() {
        let v = parse("[00:01.20]Satu\n[00:04.00][00:06.00]Dua");
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].0, 1200);
        assert_eq!(v.partition_point(|x| x.0 <= 4500), 2);
    }
    #[test]
    fn circle() {
        assert_eq!(alpha(0, 0, 26), 0);
        assert_eq!(alpha(13, 13, 26), 255);
        assert_eq!(alpha(147, 147, 148), 0);
    }
}
