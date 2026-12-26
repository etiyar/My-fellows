//! Updates from the release page. The system's own `curl` downloads, so nothing is put into quarantine: only the very first
//! start asks for "Open Anyway". The checksum is the one GitHub gives for the file.
use kedi_core::dil::{t, tf};
use kedi_core::guncelleme::{mac_update, Package};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

const LIST: &str = "https://api.github.com/repos/etiyar/My-fellows/releases?per_page=30";
const MOST: &str = "104857600";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    Found(Package),
    Loading,
    /// Installed: this app has to be opened again.
    Ready(PathBuf),
    Failed(String),
}

impl State {
    pub fn text(&self) -> String {
        match self {
            State::Idle => String::new(),
            State::Checking => t("Denetleniyor...").into(),
            State::UpToDate => tf("Güncelsin (v{}).", &[VERSION]),
            State::Found(p) => tf("Yeni sürüm var: {} (indir ve kur)", &[&format!("v{}", p.version)]),
            State::Loading => t("İndiriliyor...").into(),
            State::Ready(_) => t("Kuruluyor...").into(),
            State::Failed(why) => why.clone(),
        }
    }
}

#[derive(Clone)]
pub struct Updater(Arc<Mutex<State>>);

impl Updater {
    pub fn new() -> Updater {
        Updater(Arc::new(Mutex::new(State::Idle)))
    }

    pub fn state(&self) -> State {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn set(&self, s: State) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = s;
    }

    fn work(&self, now: State, trouble: &'static str, f: impl FnOnce() -> Result<State, String> + Send + 'static) {
        self.set(now);
        let me = self.clone();
        std::thread::spawn(move || me.set(f().unwrap_or_else(|e| State::Failed(tf(trouble, &[&e])))));
    }

    /// Looks for a new version, or installs the one that was found.
    pub fn go(&self) {
        match self.state() {
            State::Checking | State::Loading | State::Ready(_) => {}
            State::Found(p) => self.work(State::Loading, "Kurulamadı: {}", move || {
                let app = bundle(&std::env::current_exe().map_err(|e| e.to_string())?)?;
                let zip = curl(&["--max-time", "600", "--max-filesize", MOST], &p.url)?;
                install(&zip, &p.sha256, &app)?;
                Ok(State::Ready(app))
            }),
            _ => self.work(State::Checking, "Denetlenemedi: {}", || {
                let json = String::from_utf8_lossy(&curl(&["--max-time", "15", "--max-filesize", "4194304"], LIST)?).into_owned();
                Ok(mac_update(&json, VERSION)?.map_or(State::UpToDate, State::Found))
            }),
        }
    }
}

fn curl(options: &[&str], url: &str) -> Result<Vec<u8>, String> {
    let agent = format!("MyFellows/{VERSION}");
    let o = Command::new("/usr/bin/curl")
        .args(["--silent", "--show-error", "--fail", "--location", "--proto", "=https", "--proto-redir", "=https", "--user-agent", &agent])
        .args(options)
        .arg(url)
        .output()
        .map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(o.stdout)
    } else {
        Err(tf("Ağa ulaşılamadı: {}", &[String::from_utf8_lossy(&o.stderr).trim()]))
    }
}

/// `X.app` of `X.app/Contents/MacOS/program`.
pub fn bundle(exe: &Path) -> Result<PathBuf, String> {
    let app = exe.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app"));
    let app = app.ok_or_else(|| t("Uygulama kendi klasöründen çalışmıyor").to_string())?;
    // macOS runs an app that was never moved after the download from a read-only copy.
    if app.components().any(|c| c.as_os_str() == "AppTranslocation") {
        return Err(t("Önce uygulamayı Uygulamalar klasörüne taşı, sonra güncelle").into());
    }
    Ok(app.to_path_buf())
}

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let o = Command::new(program).args(args).output().map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(())
    } else {
        Err(format!("{program}: {}", String::from_utf8_lossy(&o.stderr).trim()))
    }
}

/// Checks the package and puts the app in it into the place of `app`. If anything fails, the old one stays.
pub fn install(zip: &[u8], sha256: &str, app: &Path) -> Result<(), String> {
    let sum: String = Sha256::digest(zip).iter().map(|b| format!("{b:02x}")).collect();
    if sum != sha256 {
        return Err("SHA-256".into());
    }
    let near = app.parent().ok_or("no folder")?.join(format!(".my-fellows-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&near);
    let done = swap(zip, app, &near);
    let _ = fs::remove_dir_all(&near);
    done
}

fn swap(zip: &[u8], app: &Path, near: &Path) -> Result<(), String> {
    let text = |e: std::io::Error| e.to_string();
    let (file, new, old) = (near.join("new.zip"), near.join("new"), near.join("old.app"));
    fs::create_dir(near).map_err(text)?;
    fs::write(&file, zip).map_err(text)?;
    run("/usr/bin/ditto", &["-x".as_ref(), "-k".as_ref(), file.as_ref(), new.as_ref()])?;
    let fresh = fs::read_dir(&new)
        .map_err(text)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .ok_or("no app in the package")?;
    run("/usr/bin/codesign", &["--verify".as_ref(), "--strict".as_ref(), fresh.as_ref()])?;
    fs::rename(app, &old).map_err(text)?;
    if let Err(e) = fs::rename(&fresh, app) {
        let _ = fs::rename(&old, app);
        return Err(e.to_string());
    }
    Ok(())
}

/// Opens `app` as soon as this program has ended.
pub fn open_after_us(app: &Path) {
    let wait = "while kill -0 \"$1\" 2>/dev/null; do sleep 0.2; done; /usr/bin/open \"$0\"";
    let _ = Command::new("/bin/sh").arg("-c").arg(wait).arg(app).arg(std::process::id().to_string()).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_app_in_its_own_place_is_replaced() {
        let app = Path::new("/Applications/My Fellows.app");
        assert_eq!(bundle(&app.join("Contents/MacOS/my-fellows")).as_deref(), Ok(app));
        assert!(bundle(Path::new("/tmp/target/release/kedi-mac")).is_err());
        assert!(bundle(Path::new("/private/var/folders/x/AppTranslocation/1/d/My Fellows.app/Contents/MacOS/my-fellows")).is_err());
    }

    #[test]
    fn a_damaged_package_changes_nothing() {
        let d = std::env::temp_dir().join(format!("mf-update-{}", std::process::id()));
        let app = d.join("A.app");
        fs::create_dir_all(&app).unwrap();
        assert!(install(b"x", &"0".repeat(64), &app).is_err());
        let sum: String = Sha256::digest(b"x").iter().map(|b| format!("{b:02x}")).collect();
        assert!(install(b"x", &sum, &app).is_err());
        assert!(app.is_dir());
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1, "nothing is left lying about");
        fs::remove_dir_all(&d).unwrap();
    }
}
