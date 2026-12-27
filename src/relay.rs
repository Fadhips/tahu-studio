// FFmpeg public AVIO API. Keep the publishing URL out of process arguments.
use std::{
    ffi::{c_void, CString},
    io::Read,
    ptr::null_mut,
    sync::mpsc::Sender,
    time::Instant,
};
type P = *mut c_void;
extern "C" {
    fn dlopen(name: *const i8, flags: i32) -> P;
    fn dlsym(h: P, n: *const i8) -> P;
}
#[repr(C)]
struct Interrupt {
    check: extern "C" fn(P) -> i32,
    data: P,
}
extern "C" fn timeout(p: P) -> i32 {
    unsafe { ((*(p as *const Instant)).elapsed().as_secs() >= 12) as i32 }
}
pub fn publish(mut input: impl Read, url: String, ready: Sender<()>) -> Result<(), &'static str> {
    let lib = "Pustaka FFmpeg tidak cocok.";
    let net = "Koneksi gagal. Periksa jaringan, URL, dan kunci LIVE.";
    let url = CString::new(url).map_err(|_| net)?;
    unsafe {
        let (v, h) = (58..=62)
            .rev()
            .find_map(|v| {
                let n = CString::new(format!("libavformat.so.{v}")).unwrap();
                let h = dlopen(n.as_ptr(), 2);
                (!h.is_null()).then_some((v, h))
            })
            .ok_or(lib)?;
        macro_rules! api {
            ($s:literal,$t:ty) => {{
                let p = dlsym(h, concat!($s, "\0").as_ptr().cast());
                if p.is_null() {
                    return Err(lib);
                }
                std::mem::transmute::<P, $t>(p)
            }};
        }
        let open = api!(
            "avio_open2",
            unsafe extern "C" fn(*mut P, *const i8, i32, *const Interrupt, P) -> i32
        );
        let write = api!("avio_write", unsafe extern "C" fn(P, *const u8, i32));
        let flush = api!("avio_flush", unsafe extern "C" fn(P));
        let close = api!("avio_close", unsafe extern "C" fn(P) -> i32);
        api!("av_log_set_level", unsafe extern "C" fn(i32))(-8);
        let mut io = null_mut();
        let mut start = Instant::now();
        let cb = Interrupt {
            check: timeout,
            data: std::ptr::addr_of_mut!(start).cast(),
        };
        let mut buf = [0u8; 32768];
        let mut n = input.read(&mut buf).map_err(|_| net)?;
        if n == 0 {
            return Err("FFmpeg gagal memulai video.");
        }
        if open(&mut io, url.as_ptr(), 2, &cb, null_mut()) < 0 {
            return Err(net);
        }
        let mut sent = false;
        let mut good = true;
        while n > 0 {
            std::ptr::write(cb.data.cast::<Instant>(), Instant::now());
            write(io, buf.as_ptr(), n as i32);
            flush(io);
            // Public AVIOContext.error on x86_64. FFmpeg 4 has the older layout.
            let offset = if v == 58 { 120 } else { 84 };
            if *io.byte_add(offset).cast::<i32>() < 0 {
                good = false;
                break;
            }
            if !sent {
                let _ = ready.send(());
                sent = true;
            }
            match input.read(&mut buf) {
                Ok(k) => n = k,
                Err(_) => {
                    good = false;
                    break;
                }
            }
        }
        if close(io) < 0 || !good {
            Err(net)
        } else {
            Ok(())
        }
    }
}
