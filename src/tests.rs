use crate::{capture::*, encoder::Encoder, media::*, mixer::*};
use std::{
    process::Command,
    sync::{atomic::Ordering, Arc, Mutex},
    thread::sleep,
    time::Duration,
};
#[test]
fn obs_audio() {
    let f = crate::fader::Fader::create(crate::FADER_IEC).unwrap();
    f.set_deflection(0.75);
    assert_eq!(f.db(), -9.);
    let q = [Queue::default(), Queue::default()];
    q[0].lock().unwrap().push_back(1500);
    q[1].lock().unwrap().push_back(2300);
    assert_eq!(mix(&q, [1., 0.5], 1), 2650i16.to_le_bytes());
}
#[test]
fn simulated_camera() {
    let mut l = Layer::new(
        Choice {
            target: Target::Camera("mock".into()),
            name: "virtual".into(),
        },
        true,
    );
    let mut v = vec![];
    for _ in 0..30 {
        v = unsafe { render(std::slice::from_mut(&mut l), 720, 1280) };
        if l.ok {
            break;
        }
        sleep(Duration::from_millis(60))
    }
    assert!(l.ok);
    assert!(v.iter().any(|x| *x > 100));
    assert!(l.rect[2] < 310.);
    l.visible = false;
    assert!(unsafe { render(&mut [l], 720, 1280) }
        .iter()
        .all(|x| *x == 0));
}
#[test]
#[ignore]
fn local_rtmp() {
    let dest = "rtmp://127.0.0.1:19491/live/test";
    let file = format!("/tmp/tahu-test-{}.flv", std::process::id());
    let mut receiver = Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-n",
            "-listen",
            "1",
            "-i",
            dest,
            "-c",
            "copy",
            &file,
        ])
        .spawn()
        .unwrap();
    sleep(Duration::from_millis(500));
    let format = profile(1, false);
    let frame = Arc::new(Mutex::new(Arc::new(vec![60u8; 720 * 1280 * 4])));
    let mut j = run(
        Encoder::Cpu,
        format,
        Some(dest.into()),
        String::new(),
        frame.clone(),
        Default::default(),
        Default::default(),
    )
    .unwrap();
    j.ready.recv_timeout(Duration::from_secs(8)).expect("RTMP");
    sleep(Duration::from_secs(1));
    *frame.lock().unwrap() = Arc::new(vec![200; 720 * 1280 * 4]);
    sleep(Duration::from_secs(2));
    j.done.store(true, Ordering::Relaxed);
    let status = j.child.wait().unwrap();
    assert!(status.success(), "{}", j.errors.join().unwrap());
    assert!(j.result.join().unwrap().is_ok());
    assert!(receiver.wait().unwrap().success());
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name,width,height,r_frame_rate:format=duration",
            &file,
        ])
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&out.stdout);
    println!("{file} {report}");
    assert!(
        report.contains("h264")
            && report.contains("aac")
            && report.contains("width=720")
            && report.contains("height=1280")
            && report.contains("24/1")
    );
}
