use crate::{
    encoder::Encoder,
    mixer::{mix, Queue},
    relay,
};
use std::{
    io::{Read, Write},
    os::unix::{io::AsRawFd, net::UnixStream, process::CommandExt},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
pub type Frame = Arc<Mutex<Arc<Vec<u8>>>>;
pub type Gains = Arc<Mutex<[f32; 2]>>;
pub struct Job {
    pub child: Child,
    pub encoder: Encoder,
    pub ready: Receiver<()>,
    pub started: Instant,
    pub file: Option<String>,
    pub errors: JoinHandle<String>,
    pub result: JoinHandle<Result<(), &'static str>>,
    pub done: Arc<AtomicBool>,
}
pub fn profile(i: i32, wide: bool) -> (i32, i32, i32, i32) {
    let (w, h, f, b) = match i {
        0 => (540, 960, 20, 1500),
        2 => (720, 1280, 30, 3000),
        _ => (720, 1280, 24, 2200),
    };
    if wide {
        (h, w, f, b)
    } else {
        (w, h, f, b)
    }
}
extern "C" {
    fn fcntl(fd: i32, cmd: i32, arg: i32) -> i32;
}
pub fn run(
    encoder: Encoder,
    format: (i32, i32, i32, i32),
    url: Option<String>,
    path: String,
    frame: Frame,
    inputs: [Queue; 2],
    gains: Gains,
) -> Result<Job, &'static str> {
    let (w, h, f, b) = format;
    let (reader, mut writer) = UnixStream::pair().map_err(|_| "Audio tidak siap.")?;
    let fd = reader.as_raw_fd();
    let mut c = Command::new("ffmpeg");
    encoder.init(&mut c);
    c.args([
        "-nostdin",
        "-loglevel",
        "error",
        "-n",
        "-filter_threads",
        "2",
        "-thread_queue_size",
        "3",
        "-f",
        "rawvideo",
        "-pixel_format",
        "bgr0",
        "-video_size",
        &format!("{w}x{h}"),
        "-framerate",
        &f.to_string(),
        "-i",
        "pipe:0",
        "-thread_queue_size",
        "16",
        "-probesize",
        "4096",
        "-analyzeduration",
        "0",
        "-f",
        "s16le",
        "-ar",
        "48000",
        "-ac",
        "2",
        "-i",
        &format!("pipe:{fd}"),
        "-vf",
        &format!("setsar=1{}", encoder.filter()),
    ]);
    encoder.output(&mut c, f, b);
    c.args(["-c:a", "aac", "-b:a", "128k", "-shortest"]);
    let file = if url.is_some() {
        c.args(["-flvflags", "no_duration_filesize", "-f", "flv", "pipe:1"])
            .stdout(Stdio::piped());
        None
    } else {
        c.arg(&path).stdout(Stdio::null());
        Some(path)
    };
    unsafe {
        c.pre_exec(move || {
            if fcntl(fd, 2, 0) == 0 {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error())
            }
        });
    }
    let mut child = c
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "FFmpeg gagal dijalankan.")?;
    drop(reader);
    let mut e = child.stderr.take().unwrap();
    let errors = thread::spawn(move || {
        let mut b = vec![];
        let _ = e.by_ref().take(2000).read_to_end(&mut b);
        let _ = std::io::copy(&mut e, &mut std::io::sink());
        String::from_utf8_lossy(&b).into_owned()
    });
    let (tx, ready) = mpsc::channel();
    let out = child.stdout.take();
    let result = thread::spawn(move || {
        if let Some(url) = url {
            relay::publish(out.unwrap(), url, tx)
        } else {
            Ok(())
        }
    });
    let done = Arc::new(AtomicBool::new(false));
    let started = Instant::now();
    let stop = done.clone();
    let mut video = child.stdin.take().unwrap();
    thread::spawn(move || {
        let mut i = 0u64;
        while !stop.load(Ordering::Relaxed) {
            let pixels = frame.lock().unwrap().clone();
            if pixels.len() != (w * h * 4) as usize || video.write_all(&pixels).is_err() {
                break;
            }
            i += 1;
            thread::sleep(
                Duration::from_secs_f64(i as f64 / f as f64).saturating_sub(started.elapsed()),
            );
        }
    });
    let stop = done.clone();
    for q in &inputs {
        q.lock().unwrap().clear()
    }
    thread::spawn(move || {
        let mut i = 0;
        while !stop.load(Ordering::Relaxed) {
            let levels = *gains.lock().unwrap();
            if writer.write_all(&mix(&inputs, levels, 1920)).is_err() {
                break;
            }
            i += 1;
            thread::sleep(Duration::from_millis(20 * i).saturating_sub(started.elapsed()));
        }
    });
    Ok(Job {
        child,
        encoder,
        ready,
        started,
        file,
        errors,
        result,
        done,
    })
}
