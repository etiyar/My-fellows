//! What the shell asks the system for, without AppKit: files, clock, battery, start at login.
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicI32, Ordering};

const LABEL: &str = "io.github.etiyar.my-fellows";

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/tmp".into()))
}

/// Everything of ours is here. `MY_FELLOWS_HOME` moves it (tests).
pub fn home_dir() -> PathBuf {
    std::env::var_os("MY_FELLOWS_HOME").map_or_else(|| home().join("Library/Application Support/My Fellows"), PathBuf::from)
}

pub fn log(s: &str) {
    eprintln!("{s}");
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(home_dir().join("my-fellows.log")) {
        let _ = std::io::Write::write_all(&mut f, format!("{s}\n").as_bytes());
    }
}

/// (minute of the day, day of the week with Monday 0, (year, month, day))
pub fn clock() -> (u16, u8, (u16, u8, u8)) {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut t: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut t);
        ((t.tm_hour * 60 + t.tm_min) as u16, ((t.tm_wday + 6) % 7) as u8, ((t.tm_year + 1900) as u16, t.tm_mon as u8 + 1, t.tm_mday as u8))
    }
}

/// Charge in per cent, -1 without a battery; plus 1000 while the cable is in.
static BATTERY: AtomicI32 = AtomicI32::new(-1);

/// Asks for the battery now and then in the background.
pub fn watch_battery() {
    std::thread::spawn(|| loop {
        if let Ok(o) = Command::new("/usr/bin/pmset").args(["-g", "batt"]).output() {
            BATTERY.store(battery_from(&String::from_utf8_lossy(&o.stdout)), Ordering::Relaxed);
        }
        std::thread::sleep(std::time::Duration::from_secs(10));
    });
}

pub fn battery() -> (Option<u8>, bool) {
    match BATTERY.load(Ordering::Relaxed) {
        -1 => (None, false),
        v => (Some((v % 1000) as u8), v >= 1000),
    }
}

fn battery_from(s: &str) -> i32 {
    let Some(end) = s.find('%') else { return -1 };
    let digits: String = s[..end].chars().rev().take_while(char::is_ascii_digit).collect();
    let Ok(pct) = digits.chars().rev().collect::<String>().parse::<i32>() else { return -1 };
    pct.min(100) + if s.contains("'AC Power'") { 1000 } else { 0 }
}

fn agent() -> PathBuf {
    home().join("Library/LaunchAgents").join(format!("{LABEL}.plist"))
}

pub fn starts_at_login() -> bool {
    agent().is_file()
}

pub fn start_at_login(on: bool) -> std::io::Result<()> {
    if !on {
        return fs::remove_file(agent());
    }
    let exe = std::env::current_exe()?.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;");
    let dir = agent();
    fs::create_dir_all(dir.parent().unwrap_or(&dir))?;
    fs::write(
        dir,
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\"><dict><key>Label</key><string>{LABEL}</string>\
             <key>ProgramArguments</key><array><string>{exe}</string></array>\
             <key>RunAtLoad</key><true/></dict></plist>\n"
        ),
    )
}

pub fn open(what: &std::ffi::OsStr) {
    let _ = Command::new("/usr/bin/open").arg(what).spawn();
}

/// Only one of us at a time. The file stays locked as long as it is open.
pub fn only_one() -> Option<fs::File> {
    use std::os::fd::AsRawFd;
    let f = fs::File::create(home_dir().join("running.lock")).ok()?;
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(f)
}

#[cfg(test)]
mod tests {
    use super::battery_from;

    #[test]
    fn the_battery_is_read() {
        let on = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t87%; charging; 1:02 remaining present: true\n";
        assert_eq!(battery_from(on), 1087);
        assert_eq!(battery_from(&on.replace("AC Power", "Battery Power").replace("87%", "100%")), 100);
        assert_eq!(battery_from("Now drawing from 'AC Power'\n"), -1);
    }
}
