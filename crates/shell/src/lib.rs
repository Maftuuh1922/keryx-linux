use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Matte,
    Glass,
    Lite,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    Akropolis,
    Talaria,
    Nox,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pref {
    pub id: bool,
    pub finish: Finish,
    pub contrast: bool,
    pub art: Art,
    pub welcomed: bool,
}
impl Default for Pref {
    fn default() -> Self {
        Self {
            id: true,
            finish: Finish::Matte,
            contrast: false,
            art: Art::Akropolis,
            welcomed: false,
        }
    }
}
impl Art {
    pub fn slug(self) -> &'static str {
        match self {
            Self::Akropolis => "akropolis",
            Self::Talaria => "talaria",
            Self::Nox => "nox",
        }
    }
    pub fn gold(self) -> &'static str {
        match self {
            Self::Akropolis => "#edc68b",
            Self::Talaria => "#acd0d6",
            Self::Nox => "#b9b1eb",
        }
    }
    pub fn path(self) -> PathBuf {
        Path::new("/usr/share/keryx/wallpapers").join(format!("{}.png", self.slug()))
    }
}
impl Pref {
    pub fn text(&self) -> String {
        format!(
            "lang={}\nfinish={}\ncontrast={}\nwallpaper={}\nwelcomed={}\n",
            if self.id { "id" } else { "en" },
            match self.finish {
                Finish::Matte => "matte",
                Finish::Glass => "transparent",
                Finish::Lite => "lite",
            },
            self.contrast,
            self.art.slug(),
            self.welcomed
        )
    }
    pub fn parse(s: &str) -> Self {
        let mut p = Self::default();
        for l in s.lines() {
            match l.split_once('=') {
                Some(("lang", "en")) => p.id = false,
                Some(("lang", "id")) => p.id = true,
                Some(("finish", "transparent")) => p.finish = Finish::Glass,
                Some(("finish", "lite")) => p.finish = Finish::Lite,
                Some(("finish", "matte")) => p.finish = Finish::Matte,
                Some(("wallpaper", "nox")) => p.art = Art::Nox,
                Some(("wallpaper", "talaria")) => p.art = Art::Talaria,
                Some(("wallpaper", "akropolis")) => p.art = Art::Akropolis,
                Some(("contrast", "true")) => p.contrast = true,
                Some(("contrast", "false")) => p.contrast = false,
                Some(("welcomed", "true")) => p.welcomed = true,
                Some(("welcomed", "false")) => p.welcomed = false,
                _ => (),
            }
        }
        p
    }
    pub fn css(&self) -> String {
        let (surface, card, ink, sub, edge) = if self.contrast {
            ("#080808", "#111111", "#ffffff", "#eeeeee", "#ffffff")
        } else {
            (
                match self.finish {
                    Finish::Glass => "rgba(23,25,29,0.90)",
                    _ => "#191b1f",
                },
                "#24272b",
                "#f3eee5",
                "#c2c2be",
                "#575852",
            )
        };
        let r = if self.finish == Finish::Lite {
            "5px"
        } else {
            "14px"
        };
        format!("window.keryx {{ background-color: {surface}; color: {ink}; }} window.keryx label {{ color: {ink}; }} window.keryx .eyebrow {{ color: {gold}; font-size: 11px; font-weight: bold; letter-spacing: 2px; }} window.keryx .title {{ font-size: 27px; font-weight: bold; }} window.keryx .muted {{ color: {sub}; font-size: 13px; }} window.keryx .section {{ color: {gold}; font-weight: bold; margin-top: 5px; }} window.keryx button {{ background-image:none; background-color:{card};color:{ink}; border:1px solid {edge};border-radius:{r};padding:6px 10px;box-shadow:none;text-shadow:none;transition:none; }} window.keryx button.selected,window.keryx button:hover,window.keryx button:focus {{border-color:{gold};}} window.keryx button:focus {{outline:2px solid {gold};outline-offset:-3px;}} window.keryx button:disabled {{opacity:0.58;}}",gold=if self.contrast{"#ffe596"}else{self.art.gold()})
    }
}
pub fn location() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".config"))
        })
        .map(|p| p.join("keryx/appearance.conf"))
}
pub fn save(path: &Path, p: &Pref) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp = folder.join(format!(".appearance-{}-{}", std::process::id(), t));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let put = (|| {
        f.write_all(p.text().as_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if put.is_err() {
        let _ = fs::remove_file(tmp);
    }
    put
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        for art in [Art::Akropolis, Art::Talaria, Art::Nox] {
            for finish in [Finish::Lite, Finish::Glass, Finish::Matte] {
                let p = Pref {
                    id: false,
                    finish,
                    art,
                    contrast: true,
                    welcomed: true,
                };
                assert_eq!(Pref::parse(&p.text()), p);
                assert!(p.css().contains("#ffffff"));
            }
        }
    }
    #[test]
    fn unknown_fields_inert() {
        assert_eq!(
            Pref::parse("wallpaper=../../tmp/injected\nexec=whoami\n"),
            Pref::default()
        )
    }
    #[test]
    fn file_is_replaced() {
        let dir = env::temp_dir().join(format!("keryx-pref-test-{}", std::process::id()));
        let path = dir.join("appearance.conf");
        let p = Pref::default();
        save(&path, &p).unwrap();
        let mut q = p.clone();
        q.id = false;
        save(&path, &q).unwrap();
        assert_eq!(Pref::parse(&fs::read_to_string(&path).unwrap()), q);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
