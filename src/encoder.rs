use std::{
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoder {
    Vaapi,
    Qsv,
    Cpu,
}
const DEVICE: &str = "/dev/dri/renderD128";
impl Encoder {
    pub fn name(self) -> &'static str {
        match self {
            Self::Vaapi => "VAAPI",
            Self::Qsv => "Intel QSV",
            Self::Cpu => "CPU x264",
        }
    }
    pub fn init(self, c: &mut Command) {
        match self {
            Self::Vaapi => {
                c.args(["-vaapi_device", DEVICE]);
            }
            Self::Qsv => {
                c.args(["-qsv_device", DEVICE]);
            }
            _ => {}
        }
    }
    pub fn filter(self) -> &'static str {
        match self {
            Self::Vaapi => ",format=nv12,hwupload",
            Self::Qsv => ",format=nv12",
            _ => "",
        }
    }
    pub fn output(self, c: &mut Command, f: i32, b: i32) {
        match self {
            Self::Vaapi => {
                c.args(["-c:v", "h264_vaapi", "-bf", "0", "-async_depth", "2"]);
            }
            Self::Qsv => {
                c.args([
                    "-c:v",
                    "h264_qsv",
                    "-bf",
                    "0",
                    "-async_depth",
                    "2",
                    "-preset",
                    "veryfast",
                    "-look_ahead",
                    "0",
                ]);
            }
            Self::Cpu => {
                c.args([
                    "-c:v",
                    "libx264",
                    "-preset",
                    "ultrafast",
                    "-tune",
                    "zerolatency",
                    "-threads",
                    "3",
                    "-pix_fmt",
                    "yuv420p",
                    "-sc_threshold",
                    "0",
                ]);
            }
        }
        c.args([
            "-r",
            &f.to_string(),
            "-g",
            &(2 * f).to_string(),
            "-b:v",
            &format!("{b}k"),
            "-maxrate",
            &format!("{b}k"),
            "-bufsize",
            &format!("{}k", 2 * b),
        ]);
    }
    fn probe(self) -> bool {
        let mut c = Command::new("ffmpeg");
        self.init(&mut c);
        c.args([
            "-nostdin",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=720x1280:rate=24",
            "-vf",
            &format!("setsar=1{}", self.filter()),
        ]);
        self.output(&mut c, 24, 2200);
        let Ok(mut p) = c
            .args(["-frames:v", "8", "-f", "flv", "pipe:1"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return false;
        };
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(4) {
            if let Ok(Some(s)) = p.try_wait() {
                return s.success();
            }
            thread::sleep(Duration::from_millis(30));
        }
        let _ = p.kill();
        let _ = p.wait();
        false
    }
    pub fn detect() -> Self {
        if std::path::Path::new(DEVICE).exists() {
            for enc in [Self::Vaapi, Self::Qsv] {
                if enc.probe() {
                    return enc;
                }
            }
        }
        Self::Cpu
    }
}
#[test]
fn cpu_probe() {
    assert!(Encoder::Cpu.probe())
}
