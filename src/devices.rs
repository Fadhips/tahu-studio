use std::{env, fs, io, path::PathBuf, process::Command};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub title: String,
}
fn parse(raw: &str, desktop: bool) -> Vec<Device> {
    let mut devices = Vec::new();
    for block in raw.split("Source #").skip(1) {
        let field = |key: &str| {
            block
                .lines()
                .find_map(|l| l.trim().strip_prefix(key).map(str::trim))
        };
        let Some(id) = field("Name:") else { continue };
        let monitor = id.ends_with(".monitor")
            || field("Monitor of Sink:")
                .is_some_and(|m| !matches!(m, "n/a" | "4294967295" | "-1" | ""));
        if monitor != desktop || id.is_empty() {
            continue;
        }
        let title = field("Description:")
            .unwrap_or(id)
            .trim_start_matches("Monitor of ")
            .to_string();
        devices.push(Device {
            id: id.into(),
            title,
        })
    }
    devices
}
pub fn list(desktop: bool) -> io::Result<Vec<Device>> {
    let r = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(["list", "sources"])
        .output()?;
    if !r.status.success() {
        return Err(io::Error::other("Audio server unavailable"));
    }
    Ok(parse(&String::from_utf8_lossy(&r.stdout), desktop))
}
fn path(desktop: bool) -> io::Result<PathBuf> {
    let root = env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|s| PathBuf::from(s).join(".config")))
        .ok_or_else(|| io::Error::other("Missing configuration folder"))?;
    Ok(root.join("tahu-studio").join(if desktop {
        "desktop.device"
    } else {
        "microphone.device"
    }))
}
pub fn load(desktop: bool) -> String {
    path(desktop)
        .and_then(|p| match fs::read_to_string(&p) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => fs::read_to_string(
                p.parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("sora-live")
                    .join(p.file_name().unwrap()),
            ),
            result => result,
        })
        .unwrap_or_default()
        .trim()
        .into()
}
pub fn save(desktop: bool, id: &str) -> io::Result<()> {
    let p = path(desktop)?;
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, id)?;
    fs::rename(tmp, p)
}
#[test]
fn separate_outputs_and_inputs() {
    let data="Source #1\n Name: usb.monitor\n Description: Monitor of Headset\n Monitor of Sink: usb\nSource #2\n Name: usb_mic\n Description: USB Mic\n Monitor of Sink: n/a\nSource #3\n Name: hdmi_loop\n Monitor of Sink: hdmi";
    assert_eq!(
        parse(data, false),
        [Device {
            id: "usb_mic".into(),
            title: "USB Mic".into()
        }]
    );
    assert_eq!(parse(data, true).len(), 2);
    assert_eq!(parse(data, true)[0].title, "Headset");
}
