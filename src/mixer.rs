use crate::fader::Fader;
use std::{
    collections::VecDeque,
    io::Read,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};
pub type Queue = Arc<Mutex<VecDeque<i16>>>;
pub struct Channel {
    pub q: Queue,
    pub peak: Arc<Mutex<f32>>,
    pub fader: Fader,
    proc: Option<Child>,
    reader: Option<thread::JoinHandle<()>>,
}
impl Channel {
    pub fn new() -> Self {
        Self {
            q: Default::default(),
            peak: Default::default(),
            fader: Fader::create(crate::FADER_IEC).unwrap(),
            proc: None,
            reader: None,
        }
    }
    pub fn update(
        &mut self,
        enabled: bool,
        desktop: bool,
        device: &str,
        value: f32,
    ) -> Result<f64, ()> {
        self.fader.set_deflection(value);
        if !enabled {
            self.shutdown();
            return Ok(0.);
        }
        if self.proc.is_none() {
            let mut c = Command::new("parec");
            c.args([
                "--client-name=Tahu Studio",
                if desktop {
                    "--stream-name=Audio desktop"
                } else {
                    "--stream-name=Mikrofon"
                },
            ]);
            if !device.is_empty() {
                if !crate::devices::list(desktop)
                    .map_err(|_| ())?
                    .iter()
                    .any(|d| d.id == device)
                {
                    return Err(());
                }
                c.arg(format!("--device={device}"));
            } else if desktop {
                let out = Command::new("pactl")
                    .arg("get-default-sink")
                    .output()
                    .map_err(|_| ())?;
                if !out.status.success() {
                    return Err(());
                }
                c.arg(format!(
                    "--device={}.monitor",
                    String::from_utf8_lossy(&out.stdout).trim()
                ));
            }
            let mut child = c
                .args([
                    "--raw",
                    "--format=s16le",
                    "--rate=48000",
                    "--channels=2",
                    "--latency-msec=35",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| ())?;
            let mut pipe = child.stdout.take().unwrap();
            let q = self.q.clone();
            let peak = self.peak.clone();
            self.reader = Some(thread::spawn(move || {
                let mut buf = [0u8; 3840];
                while pipe.read_exact(&mut buf).is_ok() {
                    let mut p = 0.;
                    let mut q = q.lock().unwrap();
                    for pair in buf.chunks_exact(2) {
                        let v = i16::from_le_bytes([pair[0], pair[1]]);
                        p = f32::max(p, (v as f32).abs() / 32768.);
                        q.push_back(v);
                    }
                    while q.len() > 9600 {
                        q.pop_front();
                    }
                    let mut peak = peak.lock().unwrap();
                    *peak = p.max(*peak * 0.84);
                }
            }));
            self.proc = Some(child)
        }
        if self
            .proc
            .as_mut()
            .unwrap()
            .try_wait()
            .ok()
            .flatten()
            .is_some()
        {
            self.shutdown();
            return Err(());
        }
        let p = *self.peak.lock().unwrap() * self.fader.mul();
        Ok(self.fader.db_to_def(crate::mul_to_db(p)).clamp(0., 1.) as f64)
    }
    pub fn shutdown(&mut self) {
        if let Some(mut p) = self.proc.take() {
            let _ = p.kill();
            let _ = p.wait();
            if let Some(t) = self.reader.take() {
                let _ = t.join();
            }
            self.q.lock().unwrap().clear();
            *self.peak.lock().unwrap() = 0.;
        }
    }
}
impl Drop for Channel {
    fn drop(&mut self) {
        self.shutdown()
    }
}
pub fn mix(inputs: &[Queue; 2], gains: [f32; 2], n: usize) -> Vec<u8> {
    let mut a = inputs[0].lock().unwrap();
    let mut b = inputs[1].lock().unwrap();
    let mut out = Vec::with_capacity(2 * n);
    for _ in 0..n {
        let sample = a.pop_front().unwrap_or(0) as f32 * gains[0]
            + b.pop_front().unwrap_or(0) as f32 * gains[1];
        out.extend_from_slice(&(sample as i16).to_le_bytes());
    }
    out
}
