#![allow(dead_code)]
mod bounds;
mod capture;
mod curves;
mod devices;
mod encoder;
mod fader;
mod gtk;
mod media;
mod mixer;
mod relay;
mod ui;
pub const FADER_CUBIC: i32 = 0;
pub const FADER_IEC: i32 = 1;
pub const FADER_LOG: i32 = 2;
pub fn db_to_mul(db: f32) -> f32 {
    10f32.powf(db / 20.)
}
pub fn mul_to_db(m: f32) -> f32 {
    20. * m.log10()
}
#[cfg(test)]
mod tests;
fn main() {
    if std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland") {
        let _ = std::process::Command::new("zenity")
            .args([
                "--error",
                "--text=Tahu Studio memerlukan sesi Cinnamon X11.",
            ])
            .status();
        return;
    }
    std::env::set_var("GDK_BACKEND", "x11");
    ui::run()
}
