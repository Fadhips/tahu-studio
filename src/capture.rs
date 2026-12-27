use crate::{
    bounds::{bounds_fit_scale, BoundsType, Vec2},
    gtk::*,
};
use std::{
    io::Read,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Monitor(i32, i32, u32, u32),
    Window(u64),
    Camera(String),
}
#[derive(Clone, Debug)]
pub struct Choice {
    pub name: String,
    pub target: Target,
}
pub fn choices(own: u64) -> Vec<Choice> {
    let mut list = vec![];
    let output = |cmd: &str, args: &[&str]| {
        Command::new(cmd)
            .args(args)
            .env("LC_ALL", "C")
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
            .unwrap_or_default()
    };
    for l in output("xrandr", &["--listmonitors"]).lines().skip(1) {
        let p: Vec<_> = l.split_whitespace().collect();
        if p.len() < 4 {
            continue;
        }
        let vals: Vec<_> = p[2]
            .split(['x', '+'])
            .filter_map(|s| s.split('/').next()?.parse::<u32>().ok())
            .collect();
        if let [w, h, x, y] = vals[..] {
            list.push(Choice {
                name: format!("Monitor  ·  {}  {w}×{h}", p[3]),
                target: Target::Monitor(x as i32, y as i32, w, h),
            })
        }
    }
    let clients = output("xprop", &["-root", "_NET_CLIENT_LIST"]);
    let ids: Vec<_> = clients
        .split([',', ' '])
        .filter_map(|s| u64::from_str_radix(s.trim().strip_prefix("0x")?, 16).ok())
        .collect();
    for l in output("xwininfo", &["-root", "-tree"]).lines() {
        let Some((id, rest)) = l.trim().split_once(' ') else {
            continue;
        };
        let Ok(id) = u64::from_str_radix(id.trim_start_matches("0x"), 16) else {
            continue;
        };
        if id == own || (!ids.is_empty() && !ids.contains(&id)) {
            continue;
        }
        let Some(title) = rest
            .trim()
            .strip_prefix('"')
            .and_then(|t| t.split_once("\"").map(|s| s.0))
        else {
            continue;
        };
        if title.is_empty()
            || title == "tahu-studio"
            || title == "Tahu Studio"
            || rest.contains(" 1x1+")
            || rest.contains(" 10x10+")
        {
            continue;
        }
        list.push(Choice {
            name: format!("Jendela  ·  {}", title.chars().take(40).collect::<String>()),
            target: Target::Window(id),
        })
    }
    for i in 0..64 {
        let path = format!("/dev/video{i}");
        if std::path::Path::new(&path).exists() {
            let label = std::fs::read_to_string(format!("/sys/class/video4linux/video{i}/name"))
                .unwrap_or_default();
            list.push(Choice {
                name: format!("Webcam  ·  {}  {path}", label.trim()),
                target: Target::Camera(path),
            })
        }
    }
    list
}
pub struct Camera {
    child: Child,
    frame: Arc<Mutex<Vec<u8>>>,
}
impl Camera {
    pub fn start(dev: &str) -> Option<Self> {
        let mut cmd = Command::new("ffmpeg");
        #[cfg(test)]
        if dev == "mock" {
            cmd.args(["-re", "-f", "lavfi", "-i", "testsrc2=size=640x480:rate=25"]);
        }
        if dev.starts_with("/dev/video") {
            cmd.args(["-f", "v4l2", "-video_size", "640x480", "-i", dev]);
        }
        let mut child = cmd
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-threads",
                "1",
                "-filter_threads",
                "1",
                "-pix_fmt",
                "bgr0",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut pipe = child.stdout.take()?;
        let frame = Arc::new(Mutex::new(vec![]));
        let dest = frame.clone();
        thread::spawn(move || {
            let mut v = vec![0u8; 640 * 480 * 4];
            while pipe.read_exact(&mut v).is_ok() {
                let mut data = dest.lock().unwrap();
                std::mem::swap(&mut *data, &mut v);
                v.resize(640 * 480 * 4, 0);
            }
        });
        Some(Self { child, frame })
    }
}
impl Drop for Camera {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
pub struct Layer {
    pub source: Choice,
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    pub fill: bool,
    pub visible: bool,
    pub rect: [f64; 4],
    pub ok: bool,
    redirected: bool,
    cam: Option<Camera>,
}
impl Layer {
    pub fn new(source: Choice, overlay: bool) -> Self {
        Self {
            source,
            x: if overlay { 0.74 } else { 0.5 },
            y: if overlay { 0.22 } else { 0.5 },
            zoom: if overlay { 0.42 } else { 1. },
            fill: false,
            visible: true,
            rect: [0.; 4],
            ok: false,
            redirected: false,
            cam: None,
        }
    }
    pub fn release(&mut self) {
        self.cam = None;
        if self.redirected {
            if let Target::Window(id) = self.source.target {
                unsafe {
                    let d = gdk_display_get_default();
                    gdk_x11_display_error_trap_push(d);
                    XCompositeUnredirectWindow(gdk_x11_display_get_xdisplay(d), id, 0);
                    gdk_x11_display_error_trap_pop(d);
                }
            }
            self.redirected = false;
        }
    }
    fn placement(&mut self, w: i32, h: i32, sw: i32, sh: i32) -> f64 {
        let fit = bounds_fit_scale(
            if self.fill {
                BoundsType::ScaleOuter
            } else {
                BoundsType::ScaleInner
            },
            Vec2::new(w as f32, h as f32),
            sw as u32,
            sh as u32,
            Vec2::new(1., 1.),
        )
        .x as f64
            * self.zoom;
        let (dw, dh) = (sw as f64 * fit, sh as f64 * fit);
        let (x, y) = (self.x * w as f64 - dw / 2., self.y * h as f64 - dh / 2.);
        self.rect = [x, y, dw, dh];
        fit
    }
    unsafe fn paint(&mut self, c: W, w: i32, h: i32, data: *mut u8, sw: i32, sh: i32, stride: i32) {
        let fit = self.placement(w, h, sw, sh);
        let [x, y, _, _] = self.rect;
        paint(c, data, sw, sh, stride, x, y, fit);
        self.ok = true;
    }
    pub unsafe fn render(&mut self, c: W, w: i32, h: i32) {
        self.ok = false;
        if !self.visible {
            return;
        }
        if let Target::Camera(ref path) = self.source.target {
            if self.cam.is_none() {
                self.cam = Camera::start(path)
            }
            if let Some(cam) = &mut self.cam {
                if cam.child.try_wait().ok().flatten().is_some() {
                    return;
                }
                let frame = cam.frame.clone();
                let mut raw = frame.lock().unwrap();
                if !raw.is_empty() {
                    self.paint(c, w, h, raw.as_mut_ptr(), 640, 480, 2560);
                }
            }
            return;
        }
        let d = gdk_display_get_default();
        let xd = gdk_x11_display_get_xdisplay(d);
        gdk_x11_display_error_trap_push(d);
        let mut pix = 0;
        let (id, x, y, sw, sh) = match self.source.target {
            Target::Monitor(x, y, sw, sh) => (XDefaultRootWindow(xd), x, y, sw, sh),
            Target::Window(id) => {
                if !self.redirected {
                    XCompositeRedirectWindow(xd, id, 0);
                    self.redirected = true;
                }
                let (mut root, mut px, mut py, mut sw, mut sh, mut b, mut depth) =
                    (0, 0, 0, 0, 0, 0, 0);
                if XGetGeometry(
                    xd, id, &mut root, &mut px, &mut py, &mut sw, &mut sh, &mut b, &mut depth,
                ) == 0
                {
                    gdk_x11_display_error_trap_pop(d);
                    return;
                }
                pix = XCompositeNameWindowPixmap(xd, id);
                (pix, 0, 0, sw, sh)
            }
            _ => unreachable!(),
        };
        let scale = self.placement(w, h, sw as i32, sh as i32);
        let [left, top, _, _] = self.rect;
        let ox = (-left / scale).floor().max(0.) as i32;
        let oy = (-top / scale).floor().max(0.) as i32;
        let cw = ((w as f64 - left) / scale).ceil().min(sw as f64) as i32 - ox;
        let ch = ((h as f64 - top) / scale).ceil().min(sh as f64) as i32 - oy;
        let image = if cw > 0 && ch > 0 && cw as i64 * ch as i64 <= 34000000 {
            XGetImage(xd, id, x + ox, y + oy, cw as u32, ch as u32, !0, 2)
        } else {
            std::ptr::null_mut()
        };
        if pix != 0 {
            XFreePixmap(xd, pix);
        }
        let err = gdk_x11_display_error_trap_pop(d);
        if !image.is_null() {
            if err == 0 && (*image).bpp == 32 {
                paint(
                    c,
                    (*image).data,
                    cw,
                    ch,
                    (*image).stride,
                    left + ox as f64 * scale,
                    top + oy as f64 * scale,
                    scale,
                );
                self.ok = true;
            }
            XDestroyImage(image);
        }
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        self.release()
    }
}
pub unsafe fn paint(c: W, data: *mut u8, w: i32, h: i32, stride: i32, x: f64, y: f64, scale: f64) {
    let s = cairo_image_surface_create_for_data(data, 1, w, h, stride);
    cairo_save(c);
    cairo_translate(c, x, y);
    cairo_scale(c, scale, scale);
    cairo_set_source_surface(c, s, 0., 0.);
    cairo_pattern_set_filter(cairo_get_source(c), 4);
    cairo_paint(c);
    cairo_restore(c);
    cairo_surface_destroy(s);
}
pub unsafe fn render(layers: &mut [Layer], w: i32, h: i32) -> Vec<u8> {
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    let s = cairo_image_surface_create_for_data(pixels.as_mut_ptr(), 1, w, h, w * 4);
    let c = cairo_create(s);
    for layer in layers {
        layer.render(c, w, h)
    }
    cairo_destroy(c);
    cairo_surface_flush(s);
    cairo_surface_destroy(s);
    pixels
}
