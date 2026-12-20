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
    Frost,
    Blur,
    Liquid,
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
    pub radius: u8,
    pub ram_percent: bool,
    pub lyrics_online: bool,
    pub alpha: u8,
    pub blur_apps: bool,
}
impl Default for Pref {
    fn default() -> Self {
        Self {
            id: true,
            finish: Finish::Matte,
            contrast: false,
            art: Art::Akropolis,
            welcomed: false,
            radius: 22,
            ram_percent: false,
            lyrics_online: false,
            alpha: 100,
            blur_apps: false,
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
            "lang={}\nfinish={}\ncontrast={}\nwallpaper={}\nwelcomed={}\nradius={}\nram_percent={}\nlyrics_online={}\nalpha={}\nblur_apps={}\n",
            if self.id { "id" } else { "en" },
            match self.finish {
                Finish::Matte => "matte",
                Finish::Glass => "transparent",
                Finish::Frost => "glass",
                Finish::Blur => "blur",
                Finish::Liquid => "liquid",
                Finish::Lite => "lite",
            },
            self.contrast,
            self.art.slug(),
            self.welcomed,
            self.radius,self.ram_percent,self.lyrics_online,self.alpha,self.blur_apps
        )
    }
    pub fn parse(s: &str) -> Self {
        let mut p = Self::default();
        for l in s.lines() {
            match l.split_once('=') {
                Some(("lyrics_online", v @ ("true" | "false"))) => p.lyrics_online = v == "true",
                Some(("alpha", v)) => p.alpha = v.parse::<u8>().map(|x| x.min(100)).unwrap_or(100),
                Some(("blur_apps", v @ ("true" | "false"))) => p.blur_apps = v == "true",
                Some(("ram_percent", v @ ("true" | "false"))) => p.ram_percent = v == "true",
                Some(("radius", v @ ("0" | "10" | "22"))) => p.radius = v.parse().unwrap_or(22),
                Some(("lang", "en")) => p.id = false,
                Some(("lang", "id")) => p.id = true,
                Some(("finish", "transparent")) => p.finish = Finish::Glass,
                Some(("finish", "glass")) => p.finish = Finish::Frost,
                Some(("finish", "liquid")) => p.finish = Finish::Liquid,
                Some(("finish", "blur")) => p.finish = Finish::Blur,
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
        let (r, g, b, ta) = match self.finish {
            Finish::Glass => (18u8, 16, 15, 0.76f32),
            Finish::Frost => (39, 34, 30, 0.73),
            Finish::Blur => (20, 17, 16, 0.56),
            Finish::Liquid => (16, 14, 14, 0.52),
            _ => (25, 23, 22, 1.0),
        };
        let base = if matches!(self.finish, Finish::Matte | Finish::Lite) {
            "#191716".to_string()
        } else {
            let a = (ta * self.alpha as f32 / 100.0).clamp(0.0, 1.0);
            format!("rgba({},{},{},{:.2})", r, g, b, a)
        };
        let root = env::current_exe()
            .ok()
            .and_then(|p| {
                p.parent()?
                    .join("../../share/keryx/previews")
                    .canonicalize()
                    .ok()
            })
            .unwrap_or_else(|| PathBuf::from("/usr/share/keryx/previews"));
        let uri = root
            .to_string_lossy()
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"/-_.".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect::<String>();
        let mut sheet = include_str!("dashboard.css").to_owned();
        if self.finish == Finish::Lite {
            sheet = sheet
                .lines()
                .filter(|line| !line.contains("url("))
                .collect::<Vec<_>>()
                .join("\n");
            sheet.push_str("\n.keryx .scene {background:@panel;border-radius:@radius;} .keryx .gallery button {min-height:32px;} .keryx .gallery button label {margin:4px;} ");
        }
        if !self.contrast && matches!(self.finish, Finish::Frost | Finish::Liquid) {
            sheet.push_str("\nwindow.keryx {background-image:linear-gradient(145deg,rgba(255,238,214,0.19),rgba(255,255,255,0.025)); border:1px solid rgba(255,242,211,0.38);border-radius:@radius;} .keryx .quick button,.keryx .nav {background-color:rgba(45,40,38,0.58);box-shadow:inset 0 1px rgba(255,255,255,0.25);}");
            if self.finish == Finish::Liquid {
                sheet.push_str("\n.keryx button:not(:disabled):not(.selected) {background-color:rgba(35,31,28,0.57);box-shadow:inset 0 1px 1px rgba(255,255,255,0.52),inset 0 -2px 3px rgba(255,216,161,0.14);} .keryx button:hover {background-color:rgba(110,88,67,0.82);} window.keryx {box-shadow:inset 0 2px 2px rgba(255,242,224,0.45),inset 0 -2px 4px rgba(230,209,189,0.25);}");
            }
        }
        sheet
            .replace(
                "@accent",
                if self.contrast {
                    "#ffe596"
                } else {
                    self.art.gold()
                },
            )
            .replace("@ink", if self.contrast { "#ffffff" } else { "#f8efe5" })
            .replace("@dim", if self.contrast { "#ffffff" } else { "#d4c6b7" })
            .replace(
                "@base",
                if self.contrast {
                    "#050505"
                } else {
                    base.as_str()
                },
            )
            .replace("@panel", if self.contrast { "#282828" } else { "#302c29" })
            .replace("@radius", &format!("{}px", self.radius))
            .replace("@small", &format!("{}px", self.radius.min(12)))
            .replace("@art", self.art.slug())
            .replace("@root", &format!("file://{uri}"))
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
    let geo = path
        .parent()
        .and_then(Path::parent)
        .map(|dir| dir.join("niri/keryx.kdl"));
    if let Some(geo) = geo {
        if let Ok(old) = fs::read_to_string(&geo) {
            if old.starts_with("// Keryx managed\n") && !geo.is_symlink() {
                let new = p.niri_rules();
                if old != new {
                    atomic(&geo, &new)?;
                }
            }
        }
    }
    atomic(path, &p.text())
}
impl Pref {
    pub fn niri_rules(&self) -> String {
        let r = self.radius;
        let mut data=format!("// Keryx managed\nwindow-rule {{ geometry-corner-radius {r}; clip-to-geometry {}; }}\n",r>0);
        if self.finish == Finish::Lite {
            data.push_str("animations { off; }\n");
        }
        if !self.contrast && matches!(self.finish, Finish::Blur | Finish::Liquid) {
            data.push_str("layer-rule {\n    match namespace=\"^keryx-island$\"\n    background-effect { blur true; xray true; }\n}\n");
        }
        if self.blur_apps
            && !self.contrast
            && matches!(
                self.finish,
                Finish::Glass | Finish::Frost | Finish::Blur | Finish::Liquid
            )
        {
            data.push_str("window-rule {\n    match app-id=\"^(alacritty|foot)$\"\n    background-effect {\n        blur true;\n        xray true;\n    }\n}\n");
        }
        data
    }
}
fn atomic(path: &Path, text: &str) -> io::Result<()> {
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
        f.write_all(text.as_bytes())?;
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
    fn dashboard_palettes() {
        for art in [Art::Akropolis, Art::Talaria, Art::Nox] {
            let p = Pref {
                art,
                ..Pref::default()
            };
            let css = p.css();
            assert!(css.contains(".scene"));
            assert!(css.contains(&format!("{}.jpg", art.slug())));
            assert!(css.contains(art.gold()));
        }
    }
    #[test]
    fn square_and_light() {
        let p = Pref::parse("radius=0\nfinish=lite\n");
        assert!(p.text().contains("radius=0\n"));
        assert!(p.css().contains("border-radius:0px"));
        assert!(!p.css().contains("url("));
        assert_eq!(Pref::parse("radius=-1"), Pref::default());
    }
    #[test]
    fn managed_geometry_only() {
        let dir = env::temp_dir().join(format!("keryx-layout-{}", std::process::id()));
        fs::create_dir_all(dir.join("niri")).unwrap();
        let conf = dir.join("keryx/appearance.conf");
        let geo = dir.join("niri/keryx.kdl");
        fs::write(&geo, "// personal").unwrap();
        let p = Pref::parse("radius=0\nfinish=lite");
        save(&conf, &p).unwrap();
        assert_eq!(fs::read_to_string(&geo).unwrap(), "// personal");
        fs::write(&geo, "// Keryx managed\n").unwrap();
        save(&conf, &p).unwrap();
        let data = fs::read_to_string(&geo).unwrap();
        assert!(data.contains("geometry-corner-radius 0"));
        assert!(data.contains("animations { off; }"));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn glass_modes_are_distinct() {
        for name in ["blur", "liquid", "glass", "transparent"] {
            let p = Pref::parse(&format!("finish={name}"));
            assert!(p.text().contains(&format!("finish={name}\n")));
            assert_ne!(p.css(), Pref::default().css());
        }
    }
    #[test]
    fn ram_is_icon_first() {
        assert!(Pref::default().text().contains("ram_percent=false"));
        assert!(Pref::parse("ram_percent=true")
            .text()
            .contains("ram_percent=true"));
    }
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
                    radius: 10,
                    ram_percent: true,
                    lyrics_online: true,
                    alpha: 80,
                    blur_apps: true,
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
    #[test]
    fn alpha_and_blur_roundtrip() {
        let mut p = Pref::default();
        p.alpha = 45;
        p.blur_apps = true;
        p.finish = Finish::Liquid;
        let q = Pref::parse(&p.text());
        assert_eq!(q.alpha, 45);
        assert!(q.blur_apps);
        assert_eq!(q.finish, Finish::Liquid);
    }
    #[test]
    fn alpha_clamps_and_blur_rule() {
        assert_eq!(Pref::parse("alpha=250").alpha, 100);
        assert_eq!(Pref::parse("alpha=abc").alpha, 100);
        assert_eq!(Pref::parse("alpha=-5").alpha, 100);
        let mut p = Pref::default();
        p.finish = Finish::Blur;
        p.blur_apps = true;
        let rules = p.niri_rules();
        assert!(rules.contains("window-rule"));
        assert!(rules.contains("alacritty|foot"));
        assert!(rules.contains("background-effect"));
        // Solid finish never emits the app-blur rule even if requested.
        p.finish = Finish::Matte;
        assert!(!p.niri_rules().contains("alacritty|foot"));
    }
    #[test]
    fn alpha_scales_transparency() {
        let mut p = Pref::default();
        p.finish = Finish::Liquid;
        p.alpha = 100;
        let full = p.css();
        p.alpha = 20;
        let low = p.css();
        assert_ne!(full, low);
        assert!(low.contains("rgba(16,14,14,"));
    }
}
