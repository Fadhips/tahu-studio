use crate::encoder::Encoder;
use crate::{gtk::*, media::*};
use std::{
    ffi::{CStr, CString},
    process::Command,
    ptr::null_mut as nil,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}
unsafe fn add(b: W, w: W, expand: bool) -> W {
    gtk_box_pack_start(b, w, expand as i32, 1, 0);
    w
}
unsafe fn label(b: W, s: &str, name: &str) -> W {
    let w = add(b, gtk_label_new(cs(s).as_ptr()), false);
    gtk_label_set_xalign(w, 0.);
    gtk_widget_set_name(w, cs(name).as_ptr());
    w
}
unsafe fn entry(b: W, s: &str) -> W {
    let w = add(b, gtk_entry_new(), false);
    gtk_entry_set_visibility(w, 0);
    gtk_entry_set_placeholder_text(w, cs(s).as_ptr());
    w
}
unsafe fn combo(b: W, opts: &[&str]) -> W {
    let w = add(b, gtk_combo_box_text_new(), false);
    for s in opts {
        gtk_combo_box_text_append_text(w, cs(s).as_ptr())
    }
    gtk_combo_box_set_active(w, 0);
    w
}
unsafe fn button(b: W, s: &str, name: &str) -> W {
    let w = add(b, gtk_button_new_with_label(cs(s).as_ptr()), true);
    gtk_widget_set_name(w, cs(name).as_ptr());
    w
}
use crate::{capture::*, mixer::Channel};
use std::sync::{atomic::Ordering, Arc};
unsafe fn name(w: W, n: &str) {
    gtk_widget_set_name(w, cs(n).as_ptr())
}
unsafe fn area(p: W, v: i32, g: i32, n: &str, pad: u32, expand: bool) -> W {
    let w = add(p, gtk_box_new(v, g), expand);
    name(w, n);
    gtk_container_set_border_width(w, pad);
    if n == "header" || n == "toolbar" {
        gtk_widget_set_vexpand(w, 0);
    }
    w
}
unsafe fn popup(w: W) -> (W, W) {
    let p = gtk_popover_new(w);
    let b = gtk_box_new(1, 9);
    gtk_container_add(p, b);
    gtk_container_set_border_width(b, 14);
    (p, b)
}
unsafe fn action(p: W, s: &str, n: &str) -> W {
    let w = if n == "tool" || s == "Pas" || s == "Isi kanvas" || s == "Pengaturan" {
        let w = add(p, gtk_button_new_with_label(cs(s).as_ptr()), false);
        name(w, n);
        w
    } else {
        button(p, s, n)
    };
    gtk_widget_set_hexpand(w, 0);
    w
}
unsafe fn tool(p: W, s: &str, tip: &str) -> W {
    let w = action(p, s, "tool");
    gtk_widget_set_tooltip_text(w, cs(tip).as_ptr());
    w
}
unsafe fn stretch(p: W) {
    add(p, gtk_box_new(0, 0), true);
}
unsafe fn text(w: W, s: &str) {
    gtk_label_set_text(w, cs(s).as_ptr())
}
unsafe fn get(w: W) -> String {
    CStr::from_ptr(gtk_entry_get_text(w))
        .to_string_lossy()
        .trim()
        .to_owned()
}
unsafe fn title(p: W, t: &str) -> W {
    let col = area(p, 1, 4, "dock", 9, true);
    label(col, t, "heading");
    col
}
struct Scene {
    title: String,
    layers: Vec<Layer>,
}
struct Strip {
    desktop: bool,
    gear: W,
    pop: W,
    devices: Vec<crate::devices::Device>,
    pick: W,
    refresh: W,
    apply: W,
    note: W,
    device: String,
    failed: bool,

    switch: W,
    bar: W,
    slider: W,
    db: W,
    channel: Channel,
}
impl Strip {
    unsafe fn new(p: W, t: &str, desktop: bool) -> Self {
        let row = area(p, 0, 3, "row", 0, false);
        let switch = add(row, gtk_check_button_new_with_label(cs(t).as_ptr()), true);
        let db = label(row, "Mati", "sub");
        let gear = add(row, gtk_button_new_with_label(c"Perangkat".as_ptr()), false);
        name(gear, "audio");
        let (pop, box_) = popup(gear);
        label(
            box_,
            if desktop {
                "Audio desktop  /  Output"
            } else {
                "Mikrofon  /  Input"
            },
            "heading",
        );
        label(
            box_,
            if desktop {
                "Pilih output yang memutar suara aplikasi atau game."
            } else {
                "Pilih mikrofon internal, USB, atau headset."
            },
            "sub",
        );
        let pick = combo(box_, &[]);
        gtk_widget_set_size_request(pick, 365, -1);
        let note = label(box_, "", "sub");
        gtk_label_set_max_width_chars(note, 46);
        gtk_label_set_line_wrap(note, 1);
        let btns = area(box_, 0, 7, "row", 0, false);
        let refresh = action(btns, "Muat ulang", "btn");
        let apply = action(btns, "Terapkan", "live");
        let device = crate::devices::load(desktop);
        gtk_widget_set_tooltip_text(
            gear,
            cs(if device.is_empty() {
                "Default sistem"
            } else {
                &device
            })
            .as_ptr(),
        );
        let bar = add(p, gtk_progress_bar_new(), false);
        let slider = add(p, gtk_scale_new_with_range(0, 0., 100., 1.), false);
        gtk_scale_set_draw_value(slider, 0);
        gtk_range_set_value(slider, 90.);
        Self {
            switch,
            bar,
            slider,
            db,
            channel: Channel::new(),
            desktop,
            gear,
            pop,
            devices: vec![],
            pick,
            refresh,
            apply,
            note,
            device,
            failed: false,
        }
    }
    unsafe fn menu(&mut self, w: W) -> bool {
        if w == self.gear || w == self.refresh {
            let result = crate::devices::list(self.desktop);
            let error = result.is_err();
            self.devices = result.unwrap_or_default();
            gtk_combo_box_text_remove_all(self.pick);
            gtk_combo_box_text_append_text(self.pick, c"Default sistem".as_ptr());
            let mut index = if self.device.is_empty() { 0 } else { -1 };
            for (i, d) in self.devices.iter().enumerate() {
                let label = if self.devices.iter().filter(|x| x.title == d.title).count() > 1 {
                    format!("{} ({})", d.title, d.id)
                } else {
                    d.title.clone()
                };
                let display = if label.chars().count() > 56 {
                    format!(
                        "{}…{}",
                        label.chars().take(38).collect::<String>(),
                        label
                            .chars()
                            .skip(label.chars().count() - 16)
                            .collect::<String>()
                    )
                } else {
                    label
                };
                gtk_combo_box_text_append_text(self.pick, cs(&display).as_ptr());
                if d.id == self.device {
                    index = i as i32 + 1
                }
            }
            gtk_combo_box_set_active(self.pick, index);
            text(
                self.note,
                if error {
                    "Server audio tidak tersedia. Coba muat ulang."
                } else if index < 0 {
                    "Perangkat tersimpan tidak tersedia. Sambungkan kembali atau pilih perangkat lain."
                } else if self.devices.is_empty() {
                    "Belum ada perangkat. Sambungkan lalu muat ulang."
                } else {
                    "Pilihan disimpan di Tahu. Centang kanal di mixer untuk mengaktifkannya."
                },
            );
            gtk_widget_show_all(self.pop);
            gtk_popover_popup(self.pop);
            return true;
        }
        if w == self.apply {
            let i = gtk_combo_box_get_active(self.pick);
            let (id, title) = if i == 0 {
                (String::new(), "Default sistem".to_string())
            } else if let Some(d) = self.devices.get((i - 1) as usize) {
                (d.id.clone(), d.title.clone())
            } else {
                text(self.note, "Pilih perangkat terlebih dahulu.");
                return true;
            };
            if crate::devices::save(self.desktop, &id).is_err() {
                text(
                    self.note,
                    "Pilihan gagal disimpan. Periksa folder konfigurasi.",
                );
                return true;
            }
            self.channel.shutdown();
            self.device = id;
            self.failed = false;
            gtk_widget_set_tooltip_text(self.gear, cs(&title).as_ptr());
            gtk_popover_popdown(self.pop);
            return true;
        }
        false
    }
    unsafe fn tick(&mut self) -> f32 {
        let enabled = gtk_toggle_button_get_active(self.switch) != 0;
        let value = gtk_range_get_value(self.slider) as f32 / 100.;
        let level = self
            .channel
            .update(enabled, self.desktop, &self.device, value);
        if level.is_err() {
            gtk_toggle_button_set_active(self.switch, 0);
            self.failed = true;
            gtk_progress_bar_set_fraction(self.bar, 0.);
            text(self.db, "Gagal");
            return 0.;
        }
        gtk_progress_bar_set_fraction(self.bar, level.unwrap());
        if enabled {
            self.failed = false;
            text(self.db, &format!("{:.1} dB", self.channel.fader.db()));
            self.channel.fader.mul()
        } else {
            text(self.db, if self.failed { "Gagal" } else { "Mati" });
            0.
        }
    }
}
struct App {
    win: W,
    canvas: W,
    quality: W,
    ratio: W,
    engine: W,
    detected: Encoder,
    probe: Option<std::thread::JoinHandle<Encoder>>,
    server: W,
    key: W,
    settings: W,
    config: W,
    scenes: Vec<Scene>,
    scene: usize,
    selected: usize,
    sc: [W; 5],
    src: [W; 5],
    new_scene: W,
    del_scene: W,
    scene_pop: W,
    scene_title: W,
    save_scene: W,
    new_src: W,
    src_pop: W,
    pick: W,
    kinds: [W; 3],
    hint: W,
    resize: Option<(f64, f64)>,
    choices: Vec<Choice>,
    insert: W,
    delete: W,
    up: W,
    down: W,
    eye: W,
    fit: W,
    fill: W,
    smaller: W,
    bigger: W,
    drag: Option<(f64, f64)>,
    preview: W,
    info: W,
    warning: W,
    status: W,
    clock: W,
    record: W,
    live: W,
    stop: W,
    folder: W,
    mix: [Strip; 2],
    frame: Frame,
    gains: Gains,
    job: Option<Job>,
    connected: bool,
    stopping: Option<Instant>,
    quit: bool,
    last: Instant,
    slow: Instant,
    format: (i32, i32, i32, i32),
    redraw: bool,
}
impl App {
    fn layers(&self) -> &Vec<Layer> {
        &self.scenes[self.scene].layers
    }
    fn layer(&mut self) -> Option<&mut Layer> {
        self.scenes[self.scene].layers.get_mut(self.selected)
    }
    unsafe fn show(&self, s: &str) {
        text(self.status, s);
        gtk_widget_set_tooltip_text(self.status, cs(s).as_ptr())
    }
    unsafe fn refresh(&mut self) {
        for (i, w) in self.sc.iter().copied().enumerate() {
            gtk_widget_set_visible(w, (i < self.scenes.len()) as i32);
            if let Some(scene) = self.scenes.get(i) {
                gtk_button_set_label(w, cs(&format!("{}   {}", i + 1, scene.title)).as_ptr());
                name(w, if i == self.scene { "selected" } else { "item" })
            }
        }
        for (i, w) in self.src.iter().copied().enumerate() {
            gtk_widget_set_visible(w, (i < self.layers().len()) as i32);
            if i < self.layers().len() {
                let k = self.layers().len() - 1 - i;
                let l = &self.layers()[k];
                let s = &l.source.name;
                gtk_button_set_label(
                    w,
                    cs(&format!(
                        "{}  {}",
                        if l.visible { "●" } else { "○" },
                        s.chars().take(25).collect::<String>()
                    ))
                    .as_ptr(),
                );
                gtk_widget_set_tooltip_text(w, cs(s).as_ptr());
                name(
                    w,
                    if k == self.selected {
                        "selected"
                    } else {
                        "item"
                    },
                );
            }
        }
        let n = self.layers().len();
        for w in [
            self.fit,
            self.fill,
            self.smaller,
            self.bigger,
            self.delete,
            self.eye,
        ] {
            gtk_widget_set_sensitive(w, (n > 0) as i32)
        }
        gtk_widget_set_sensitive(self.up, (self.selected + 1 < n) as i32);
        gtk_widget_set_sensitive(self.down, (self.selected > 0) as i32);
        gtk_widget_set_sensitive(self.new_src, (n < 5) as i32);
        gtk_widget_set_sensitive(self.new_scene, (self.scenes.len() < 5) as i32);
        gtk_widget_set_sensitive(self.del_scene, (self.scenes.len() > 1) as i32);
        self.redraw = true;
    }
    unsafe fn switch(&mut self, i: usize) {
        for l in &mut self.scenes[self.scene].layers {
            l.release()
        }
        self.scene = i;
        self.selected = self.layers().len().saturating_sub(1);
        self.refresh()
    }
    unsafe fn select_source(&mut self, kind: usize) {
        for (i, &w) in self.kinds.iter().enumerate() {
            name(w, if i == kind { "live" } else { "btn" })
        }
        self.choices = choices(gdk_x11_window_get_xid(gtk_widget_get_window(self.win)));
        self.choices.retain(|ch| match ch.target {
            Target::Monitor(..) => kind == 0,
            Target::Window(_) => kind == 1,
            Target::Camera(_) => kind == 2,
        });
        text(
            self.hint,
            match kind {
                0 => "Monitor menangkap semua yang terlihat, termasuk Tahu.",
                1 => "XComposite  ·  Gunakan mode jendela atau borderless.",
                _ => "Gunakan kamera V4L2 yang mendukung 640 × 480.",
            },
        );
        gtk_combo_box_text_remove_all(self.pick);
        if self.choices.is_empty() {
            gtk_combo_box_text_append_text(
                self.pick,
                cs([
                    "Monitor tidak ditemukan",
                    "Buka jendela game, lalu klik Game lagi",
                    "Sambungkan webcam, lalu klik Webcam lagi",
                ][kind])
                .as_ptr(),
            );
        }
        for ch in &self.choices {
            gtk_combo_box_text_append_text(self.pick, cs(&ch.name).as_ptr());
        }
        gtk_combo_box_set_active(self.pick, 0);
        gtk_widget_set_sensitive(self.insert, (!self.choices.is_empty()) as i32);
        gtk_widget_show_all(self.src_pop);
        gtk_popover_popup(self.src_pop)
    }
    unsafe fn handle(&mut self, w: W) {
        for strip in &mut self.mix {
            if strip.menu(w) {
                return;
            }
        }
        if let Some(i) = self.sc.iter().position(|&x| x == w) {
            if i < self.scenes.len() {
                self.switch(i)
            }
            return;
        }
        if let Some(i) = self.src.iter().position(|&x| x == w) {
            if i < self.layers().len() {
                self.selected = self.layers().len() - 1 - i;
                self.refresh()
            }
            return;
        }
        let k = self.selected;
        let idx = self.scene;
        if w == self.new_src {
            self.select_source(if self.layers().is_empty() { 1 } else { 2 });
            return;
        }
        if let Some(i) = self.kinds.iter().position(|x| *x == w) {
            self.select_source(i);
            return;
        }
        if w == self.insert {
            if let Some(s) = self
                .choices
                .get(gtk_combo_box_get_active(self.pick) as usize)
                .cloned()
            {
                if self.layers().iter().any(|l| l.source.target == s.target) {
                    self.show("Sumber sudah ada di adegan ini.");
                    gtk_popover_popdown(self.src_pop);
                    return;
                }
                let overlay = !self.layers().is_empty();
                self.selected = self.layers().len();
                self.scenes[idx].layers.push(Layer::new(s, overlay));
                self.show("Seret sumber di kanvas. Gulir untuk mengubah ukuran.");
            }
            gtk_popover_popdown(self.src_pop)
        } else if w == self.new_scene {
            gtk_entry_set_text(
                self.scene_title,
                cs(&format!("Adegan {}", self.scenes.len() + 1)).as_ptr(),
            );
            gtk_widget_show_all(self.scene_pop);
            gtk_popover_popup(self.scene_pop);
            return;
        } else if w == self.save_scene {
            let t = get(self.scene_title);
            if !t.is_empty() {
                self.scenes.push(Scene {
                    title: t.chars().take(16).collect(),
                    layers: vec![],
                });
                self.switch(self.scenes.len() - 1)
            }
            gtk_popover_popdown(self.scene_pop)
        } else if w == self.del_scene && self.scenes.len() > 1 {
            self.scenes.remove(idx);
            self.scene = 0;
            self.switch(0)
        } else if w == self.delete && !self.layers().is_empty() {
            self.scenes[idx].layers.remove(k);
            self.selected = k.saturating_sub(1)
        } else if w == self.up && k + 1 < self.layers().len() {
            self.scenes[idx].layers.swap(k, k + 1);
            self.selected += 1
        } else if w == self.down && k > 0 {
            self.scenes[idx].layers.swap(k, k - 1);
            self.selected -= 1
        } else if w == self.eye {
            if let Some(l) = self.layer() {
                l.visible = !l.visible;
                if !l.visible {
                    l.release()
                }
            }
        } else if w == self.fit || w == self.fill {
            let fill = w == self.fill;
            if let Some(l) = self.layer() {
                l.x = 0.5;
                l.y = 0.5;
                l.zoom = 1.;
                l.fill = fill
            }
        } else if w == self.bigger || w == self.smaller {
            self.zoom(w == self.bigger)
        } else if w == self.config {
            gtk_widget_show_all(self.settings);
            gtk_popover_popup(self.settings)
        } else if w == self.folder {
            if let Ok(dir) = directory() {
                let _ = Command::new("xdg-open").arg(dir).spawn();
            }
        } else if w == self.stop {
            self.stop()
        } else if w == self.record || w == self.live {
            if self.job.is_none() {
                if let Err(e) = self.start(w == self.live) {
                    self.show(e)
                }
            }
        }
        self.refresh()
    }
    fn zoom(&mut self, up: bool) {
        if let Some(l) = self.layer() {
            l.zoom = (l.zoom * if up { 1.1 } else { 1. / 1.1 }).clamp(0.05, 6.)
        }
        self.redraw = true;
    }
    unsafe fn buttons(&self, active: bool) {
        for w in [
            self.live,
            self.record,
            self.quality,
            self.ratio,
            self.config,
        ] {
            gtk_widget_set_sensitive(w, (!active) as i32)
        }
        gtk_widget_set_sensitive(self.stop, active as i32)
    }
    fn stop(&mut self) {
        if let Some(j) = &self.job {
            if self.stopping.is_none() {
                j.done.store(true, Ordering::Relaxed);
                self.stopping = Some(Instant::now())
            }
        }
    }
    unsafe fn start(&mut self, live: bool) -> Result<(), &'static str> {
        self.compose();
        if !self.layers().iter().any(|l| l.visible && l.ok) {
            return Err("Tambahkan sumber aktif dengan + Sumber terlebih dahulu.");
        }
        let url = if live {
            let s = get(self.server);
            let k = get(self.key);
            if !(s.starts_with("rtmp://") || s.starts_with("rtmps://"))
                || k.is_empty()
                || s.contains(char::is_whitespace)
                || k.contains(char::is_whitespace)
            {
                gtk_widget_show_all(self.settings);
                gtk_popover_popup(self.settings);
                return Err("Lengkapi URL dan Stream Key di Pengaturan.");
            }
            Some(format!(
                "{}/{}",
                s.trim_end_matches('/'),
                k.trim_start_matches('/')
            ))
        } else {
            None
        };
        let path = if live {
            String::new()
        } else {
            directory()?
                .join(format!(
                    "Tahu-{}.mkv",
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs()
                ))
                .to_string_lossy()
                .into_owned()
        };
        let enc = if gtk_combo_box_get_active(self.engine) == 0 {
            self.detected
        } else {
            Encoder::Cpu
        };
        self.job = Some(crate::media::run(
            enc,
            self.format,
            url,
            path,
            self.frame.clone(),
            [self.mix[0].channel.q.clone(), self.mix[1].channel.q.clone()],
            self.gains.clone(),
        )?);
        self.connected = false;
        self.stopping = None;
        self.buttons(true);
        self.show("Memulai…");
        if live {
            gtk_entry_set_text(self.key, c"".as_ptr())
        }
        Ok(())
    }
    unsafe fn compose(&mut self) {
        let (w, h, _, _) = self.format;
        let pixels = render(&mut self.scenes[self.scene].layers, w, h);
        *self.frame.lock().unwrap() = Arc::new(pixels);
        self.redraw = false;
        let fail = self.layers().iter().any(|l| l.visible && !l.ok);
        text(
            self.warning,
            if fail {
                "Sumber tidak tersedia  ·  periksa jendela atau kamera"
            } else if self.layers().is_empty() {
                "Klik + Sumber untuk memulai"
            } else {
                "Seret untuk memindahkan   ·   Gulir untuk mengubah ukuran"
            },
        );
        gtk_widget_queue_draw(self.canvas);
    }
    unsafe fn update(&mut self) {
        if self.probe.as_ref().is_some_and(|h| h.is_finished()) {
            self.detected = self.probe.take().unwrap().join().unwrap_or(Encoder::Cpu);
            self.buttons(false);
            self.show(&format!("Siap   •   {}", self.detected.name()));
        }
        if self.slow.elapsed().as_millis() >= 60 {
            self.slow = Instant::now();
            let a = self.mix[0].tick();
            let b = self.mix[1].tick();
            *self.gains.lock().unwrap() = [a, b];
        }
        let format = profile(
            gtk_combo_box_get_active(self.quality),
            gtk_combo_box_get_active(self.ratio) == 1,
        );
        if format != self.format {
            self.format = format;
            self.redraw = true;
        }
        let (w, h, f, _) = self.format;
        let enabled = gtk_toggle_button_get_active(self.preview) != 0;
        let step = std::time::Duration::from_secs_f64(
            1. / if self.job.is_some() { f as f64 } else { 12. },
        );
        if self.redraw || self.last.elapsed() >= step {
            if self.redraw || self.last.elapsed() > step * 2 {
                self.last = Instant::now()
            } else {
                self.last += step
            }
            if self.redraw || self.job.is_some() || enabled && !self.layers().is_empty() {
                self.compose()
            } else {
                gtk_widget_queue_draw(self.canvas);
            }
            text(self.info, &format!("{w} × {h}    •    {f} fps"));
        }
        let Some(j) = self.job.as_mut() else { return };
        if j.ready.try_recv().is_ok() {
            self.connected = true
        }
        if self.stopping.is_some_and(|t| t.elapsed().as_secs() > 5) {
            let _ = j.child.kill();
        }
        if let Ok(Some(status)) = j.child.try_wait() {
            if !j.result.is_finished() {
                return;
            }
            let j = self.job.take().unwrap();
            j.done.store(true, Ordering::Relaxed);
            let err = j.errors.join().unwrap_or_default();
            let result = j.result.join().unwrap_or(Err("Pengiriman gagal"));
            self.buttons(false);
            text(self.clock, "00:00:00");
            name(self.clock, "timer");
            if let Err(e) = result {
                self.show(e)
            } else if !status.success() || self.stopping.is_none() {
                self.show(&format!(
                    "Output terhenti. {}",
                    err.chars().take(180).collect::<String>()
                ))
            } else if let Some(path) = j.file {
                self.show(&format!("Tersimpan  •  {path}"))
            } else {
                self.show("Pengiriman berhenti. Periksa TikTok.")
            }
            if self.quit {
                gtk_main_quit()
            }
            return;
        }
        let t = j.started.elapsed().as_secs();
        let mode = if self.stopping.is_some() {
            "Menyelesaikan"
        } else if j.file.is_some() {
            "REC"
        } else if self.connected {
            "LIVE  •  Mengirim"
        } else {
            "Menghubungkan"
        };
        let enc = j.encoder.name();
        text(
            self.clock,
            &format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60),
        );
        name(self.clock, "active");
        self.show(&format!("{mode}   •   {enc}"));
    }
    unsafe fn view(&self) -> (f64, f64, f64) {
        let (w, h, _, _) = self.format;
        let aw = gtk_widget_get_allocated_width(self.canvas) as f64;
        let ah = gtk_widget_get_allocated_height(self.canvas) as f64;
        let s = ((aw - 30.) / w as f64).min((ah - 26.) / h as f64).max(0.01);
        ((aw - w as f64 * s) / 2., (ah - h as f64 * s) / 2., s)
    }
}
fn directory() -> Result<std::path::PathBuf, &'static str> {
    let p = std::path::PathBuf::from(std::env::var_os("HOME").ok_or("HOME tidak tersedia")?)
        .join("Videos/Tahu");
    std::fs::create_dir_all(&p).map_err(|_| "Tidak dapat membuat folder rekaman.")?;
    Ok(p)
}
extern "C" fn draw(_: W, c: W, p: W) -> i32 {
    unsafe {
        let a = &*(p as *const App);
        let (x, y, s) = a.view();
        let (w, h, _, _) = a.format;
        let (dw, dh) = (w as f64 * s, h as f64 * s);
        cairo_set_source_rgb(c, 0.065, 0.075, 0.098);
        cairo_paint(c);
        cairo_rectangle(c, x - 1., y - 1., dw + 2., dh + 2.);
        cairo_set_source_rgb(c, 0.24, 0.27, 0.33);
        cairo_fill(c);
        cairo_rectangle(c, x, y, dw, dh);
        cairo_set_source_rgb(c, 0.015, 0.02, 0.03);
        cairo_fill(c);
        let on = gtk_toggle_button_get_active(a.preview) != 0;
        if on && !a.layers().is_empty() {
            let frame = a.frame.lock().unwrap();
            if frame.len() == (w * h * 4) as usize {
                paint(c, frame.as_ptr() as *mut u8, w, h, w * 4, x, y, s)
            }
            if let Some(l) = a.layers().get(a.selected).filter(|l| l.visible && l.ok) {
                let [lx, ly, lw, lh] = l.rect;
                let (x0, y0, x1, y1) =
                    (x + lx * s, y + ly * s, x + (lx + lw) * s, y + (ly + lh) * s);
                let (x0, y0, x1, y1) = (x0.max(x), y0.max(y), x1.min(x + dw), y1.min(y + dh));
                cairo_set_source_rgb(c, 1., 0.27, 0.33);
                cairo_set_line_width(c, 1.5);
                cairo_rectangle(c, x0, y0, x1 - x0, y1 - y0);
                cairo_stroke(c);
                for px in [x0, x1] {
                    for py in [y0, y1] {
                        cairo_rectangle(c, px - 3., py - 3., 6., 6.);
                        cairo_fill(c)
                    }
                }
            }
        } else {
            let (cx, cy) = (x + dw / 2., y + dh / 2.);
            cairo_set_source_rgb(c, 0.32, 0.39, 0.49);
            cairo_set_line_width(c, 2.);
            cairo_rectangle(c, cx - 19., cy - 25., 38., 25.);
            cairo_stroke(c);
            cairo_rectangle(c, cx - 9., cy + 4., 18., 2.);
            cairo_fill(c);
            cairo_set_font_size(c, 12.);
            cairo_move_to(c, cx - 48., cy + 28.);
            cairo_show_text(
                c,
                if on {
                    c"Belum ada sumber".as_ptr()
                } else {
                    c"Preview nonaktif".as_ptr()
                },
            );
        }
    }
    0
}
unsafe fn coords(a: &App, e: W) -> (f64, f64) {
    let (mut x, mut y) = (0., 0.);
    gdk_event_get_coords(e, &mut x, &mut y);
    let (ox, oy, s) = a.view();
    ((x - ox) / s, (y - oy) / s)
}
extern "C" fn press(_: W, e: W, p: W) -> i32 {
    unsafe {
        let a = &mut *(p as *mut App);
        if gtk_toggle_button_get_active(a.preview) == 0 {
            return 0;
        }
        let (x, y) = coords(a, e);
        let (w, h, _, _) = a.format;
        let tol = 7. / a.view().2;
        if let Some(l) = a.layers().get(a.selected).filter(|l| l.ok && l.visible) {
            let [u, v, r, t] = l.rect;
            if ((x - u.max(0.)).abs() < tol || (x - (u + r).min(w as f64)).abs() < tol)
                && ((y - v.max(0.)).abs() < tol || (y - (v + t).min(h as f64)).abs() < tol)
            {
                a.resize = Some((
                    (x - l.x * w as f64).hypot(y - l.y * h as f64).max(1.),
                    l.zoom,
                ));
                return 1;
            }
        }
        for i in (0..a.layers().len()).rev() {
            let l = &a.layers()[i];
            let [u, v, r, t] = l.rect;
            if l.visible && l.ok && x >= u && x <= u + r && y >= v && y <= v + t {
                a.drag = Some((x / w as f64 - l.x, y / h as f64 - l.y));
                a.selected = i;
                a.refresh();
                break;
            }
        }
    }
    1
}
extern "C" fn motion(_: W, e: W, p: W) -> i32 {
    unsafe {
        let a = &mut *(p as *mut App);
        if let Some((length, zoom)) = a.resize {
            let (x, y) = coords(a, e);
            let (w, h, _, _) = a.format;
            if let Some(l) = a.layer() {
                l.zoom = (zoom * (x - l.x * w as f64).hypot(y - l.y * h as f64) / length)
                    .clamp(0.05, 6.);
                a.redraw = true;
            }
            return 1;
        }
        if let Some((dx, dy)) = a.drag {
            let (x, y) = coords(a, e);
            let (w, h, _, _) = a.format;
            if let Some(l) = a.layer() {
                l.x = (x / w as f64 - dx).clamp(0., 1.);
                l.y = (y / h as f64 - dy).clamp(0., 1.);
                a.redraw = true
            }
        }
    }
    1
}
extern "C" fn release(_: W, _: W, p: W) -> i32 {
    unsafe {
        (*(p as *mut App)).drag = None;
        (*(p as *mut App)).resize = None
    }
    1
}
extern "C" fn scroll(_: W, e: W, p: W) -> i32 {
    unsafe {
        let mut dir = 0;
        if gdk_event_get_scroll_direction(e, &mut dir) != 0 {
            (*(p as *mut App)).zoom(dir == 0)
        }
    }
    1
}
extern "C" fn poll(p: W) -> i32 {
    unsafe { (*(p as *mut App)).update() }
    1
}
extern "C" fn click(w: W, p: W) {
    unsafe { (*(p as *mut App)).handle(w) }
}
extern "C" fn close(_: W, _: W, p: W) -> i32 {
    unsafe {
        let a = &mut *(p as *mut App);
        if a.job.is_some() {
            a.quit = true;
            a.stop()
        } else {
            gtk_main_quit()
        }
    }
    1
}
pub fn run() {
    unsafe {
        gtk_init(nil(), nil());
        let css = gtk_css_provider_new();
        let style = cs(r#"
window#main, popover, menu {background:#15181f;color:#edf0f7;font-family:Sans;font-size:13px;}
#header,#footer{background:#20242e;} #toolbar{background:#1c2029;}
#brand{font-weight:900;color:#ffbc56;font-size:18px;letter-spacing:1px;}
#heading{font-weight:bold;color:#f1f4fc;font-size:14px;padding:0 0 6px 2px;}
#sub{color:#adb8cc;font-size:12px;} #timer{font-family:monospace;color:#c9d3e8;font-size:14px;} #active{font-family:monospace;color:#ff6778;font-weight:bold;font-size:14px;}
#dock{background:#222631;border-radius:5px;}
#main button,popover button,entry {background-image:none;background-color:#343b4b;color:#ecf1fb;border:1px solid transparent;border-radius:5px;box-shadow:none;text-shadow:none;min-height:26px;padding:2px 9px;}
#main button:hover,popover button:hover{background:#43516a;}
#main button:disabled{opacity:0.43;}
#main button#audio {font-size:12px;min-height:20px;padding:1px 6px;color:#cee0ff;}
#main button#tool {font-size:15px;font-weight:bold;min-width:20px;padding:1px 7px;}
#main button#item,#main button#selected {min-height:23px;padding:1px 5px;background:#292e3b;}
#main button#item:hover{background:#36425b;}
#main button#selected{background:#2e5287;color:#e7f1ff;border-color:#4878bc;}
#main button#live,popover button#live{background:#316fe0;color:white;font-weight:bold;}
#main button#live:hover,popover button#live:hover{background:#427ff5;}
#main button#stop{color:#ff8d9a;}
#main checkbutton{color:#e7ecf6;} #main check{background:#141922;border:1px solid #65738a;} #main check:checked{background:#397ce4;color:white;}
#main button label,popover button label{color:inherit;text-shadow:none;}
scale{padding:5px 7px;} scale trough{background:#111722;min-height:4px;}scale highlight{background:#72a4fa;}scale slider{min-width:12px;min-height:14px;background:#cedcf6;border-radius:3px;box-shadow:none;}
progressbar trough,progressbar progress{min-height:7px;border:0;border-radius:1px;} progressbar trough{background:#121722;}progressbar progress{background:#35cd96;}
menuitem:hover{background:#325fa4;}entry placeholder{color:#aebacf;}
"#);
        gtk_css_provider_load_from_data(css, style.as_ptr(), -1, nil());
        gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), css, 800);
        gtk_window_set_default_icon_name(c"tahu-studio".as_ptr());
        let win = gtk_window_new(0);
        gtk_window_set_title(win, c"Tahu Studio".as_ptr());
        name(win, "main");
        gtk_window_set_default_size(win, 1160, 680);
        gtk_window_set_position(win, 1);
        let root = gtk_box_new(1, 0);
        gtk_container_add(win, root);
        let header = area(root, 0, 12, "header", 8, false);
        label(header, "  TAHU", "brand");
        label(header, "Studio    /    TikTok LIVE", "sub");
        stretch(header);
        let ratio = combo(header, &["Vertikal   9:16", "Horizontal   16:9"]);
        let quality = combo(
            header,
            &[
                "Ultra Lite  ·  20 fps",
                "Eco  ·  24 fps",
                "Lancar  ·  30 fps",
            ],
        );
        gtk_combo_box_set_active(quality, 1);
        let config = action(header, "Pengaturan", "btn");
        let (settings, b) = popup(config);
        gtk_widget_set_size_request(b, 335, -1);
        label(b, "Pengaturan siaran", "heading");
        label(b, "Server TikTok LIVE", "sub");
        let server = entry(b, "Server URL  ·  rtmps://…");
        let key = entry(b, "Stream Key  ·  tidak disimpan");
        label(b, "Encoder H.264", "sub");
        let engine = combo(
            b,
            &["Otomatis  ·  VAAPI / QSV / CPU", "CPU  ·  x264 ultrafast"],
        );
        label(b, "Klik di luar untuk menutup.", "sub");
        let canvas = add(root, gtk_drawing_area_new(), true);
        gtk_widget_set_size_request(canvas, 480, 195);
        gtk_widget_set_vexpand(canvas, 1);
        gtk_widget_set_vexpand(header, 0);
        gtk_widget_add_events(canvas, (1 << 8) | (1 << 9) | (1 << 2) | (1 << 21));
        let bar = area(root, 0, 6, "toolbar", 6, false);
        let preview = add(
            bar,
            gtk_check_button_new_with_label(c"Preview".as_ptr()),
            false,
        );
        gtk_toggle_button_set_active(preview, 1);
        let fit = action(bar, "Pas", "btn");
        let fill = action(bar, "Isi kanvas", "btn");
        let smaller = tool(bar, "−", "Perkecil");
        let bigger = tool(bar, "+", "Perbesar");
        let warning = label(bar, "", "sub");
        gtk_label_set_ellipsize(warning, 3);
        gtk_widget_set_hexpand(warning, 1);
        stretch(bar);
        let info = label(bar, "", "sub");
        let docks = area(root, 0, 5, "docks", 5, false);
        let scene = title(docks, "Adegan");
        gtk_widget_set_size_request(scene, 165, -1);
        let sc =
            std::array::from_fn(|_| add(scene, gtk_button_new_with_label(c"".as_ptr()), false));
        stretch(scene);
        let row = area(scene, 0, 4, "row", 0, false);
        let new_scene = action(row, "+  Adegan", "btn");
        let del_scene = tool(row, "−", "Hapus adegan");
        let (scene_pop, b) = popup(new_scene);
        label(b, "Nama adegan", "heading");
        let scene_title = add(b, gtk_entry_new(), false);
        let save_scene = action(b, "Buat adegan", "live");
        let source = title(docks, "Sumber");
        gtk_widget_set_size_request(source, 275, -1);
        let src =
            std::array::from_fn(|_| add(source, gtk_button_new_with_label(c"".as_ptr()), false));
        stretch(source);
        let row = area(source, 0, 4, "row", 0, false);
        let new_src = action(row, "+  Sumber", "live");
        let delete = tool(row, "−", "Hapus sumber");
        let up = tool(row, "↑", "Naik satu lapisan");
        let down = tool(row, "↓", "Turun satu lapisan");
        let eye = tool(row, "◉", "Tampilkan atau sembunyikan");
        let (src_pop, b) = popup(new_src);
        label(b, "Tambahkan sumber", "heading");
        let row = area(b, 0, 5, "row", 0, false);
        let kinds = [
            action(row, "Monitor", "btn"),
            action(row, "Game / Jendela", "btn"),
            action(row, "Webcam", "btn"),
        ];
        let pick = combo(b, &[]);
        gtk_widget_set_size_request(pick, 350, -1);
        let hint = label(b, "", "sub");
        let insert = action(b, "Tambahkan ke adegan", "live");
        let mixer = title(docks, "Mixer audio");
        gtk_widget_set_size_request(mixer, 255, -1);
        let mix = [
            Strip::new(mixer, "Audio desktop", true),
            Strip::new(mixer, "Mikrofon", false),
        ];
        let controls = title(docks, "Kontrol");
        gtk_widget_set_size_request(controls, 205, -1);
        let live = action(controls, "Mulai streaming", "live");
        let record = action(controls, "●   Mulai rekaman", "btn");
        let stop = action(controls, "■   Berhenti", "stop");
        let folder = action(controls, "Buka rekaman", "btn");
        let foot = area(root, 0, 12, "footer", 7, false);
        let status = label(foot, "Memeriksa encoder…", "sub");
        gtk_label_set_ellipsize(status, 3);
        gtk_widget_set_hexpand(status, 1);
        let clock = label(foot, "00:00:00", "timer");
        let scenes = ["Utama", "Gameplay", "Webcam"]
            .into_iter()
            .map(|t| Scene {
                title: t.into(),
                layers: vec![],
            })
            .collect();
        let mut a = Box::new(App {
            win,
            canvas,
            quality,
            ratio,
            engine,
            detected: Encoder::Cpu,
            probe: Some(std::thread::spawn(Encoder::detect)),
            server,
            key,
            settings,
            config,
            scenes,
            scene: 0,
            selected: 0,
            sc,
            src,
            new_scene,
            del_scene,
            scene_pop,
            scene_title,
            save_scene,
            new_src,
            src_pop,
            pick,
            kinds,
            hint,
            resize: None,
            choices: vec![],
            insert,
            delete,
            up,
            down,
            eye,
            fit,
            fill,
            smaller,
            bigger,
            drag: None,
            preview,
            info,
            warning,
            status,
            clock,
            record,
            live,
            stop,
            folder,
            mix,
            frame: Default::default(),
            gains: Default::default(),
            job: None,
            connected: false,
            stopping: None,
            quit: false,
            last: Instant::now(),
            slow: Instant::now(),
            format: profile(1, false),
            redraw: true,
        });
        let p = (&mut *a as *mut App).cast();
        for strip in &a.mix {
            for w in [strip.gear, strip.refresh, strip.apply] {
                g_signal_connect_data(w, c"clicked".as_ptr(), click as *const (), p, nil(), 0);
            }
        }
        for w in sc.into_iter().chain(src).chain(kinds).chain([
            new_scene, del_scene, save_scene, new_src, insert, delete, up, down, eye, fit, fill,
            smaller, bigger, config, record, live, stop, folder,
        ]) {
            g_signal_connect_data(w, c"clicked".as_ptr(), click as *const (), p, nil(), 0);
        }
        for (sig, f) in [
            ("draw", draw as *const ()),
            ("button-press-event", press as *const ()),
            ("motion-notify-event", motion as *const ()),
            ("button-release-event", release as *const ()),
            ("scroll-event", scroll as *const ()),
        ] {
            g_signal_connect_data(canvas, cs(sig).as_ptr(), f, p, nil(), 0);
        }
        g_signal_connect_data(
            win,
            c"delete-event".as_ptr(),
            close as *const (),
            p,
            nil(),
            0,
        );
        gtk_widget_show_all(win);
        a.refresh();
        for w in [stop, live, record] {
            gtk_widget_set_sensitive(w, 0)
        }
        g_timeout_add(8, poll, p);
        gtk_main();
    }
}
