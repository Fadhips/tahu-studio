// GTK 3 ABI for the small set of controls in the main window.
use std::ffi::c_void;
pub type W = *mut c_void;
pub type S = *const i8;
#[link(name = "libgtk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libgdk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libgobject-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libglib-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn gtk_init(a: W, b: W);
    pub fn gtk_main();
    pub fn gtk_main_quit();
    pub fn gtk_window_new(t: i32) -> W;
    pub fn gtk_window_set_default_icon_name(s: S);
    pub fn gtk_window_set_title(w: W, s: S);
    pub fn gtk_window_set_default_size(w: W, x: i32, y: i32);
    pub fn gtk_window_set_position(w: W, p: i32);
    pub fn gtk_window_iconify(w: W);
    pub fn gtk_container_add(w: W, c: W);
    pub fn gtk_container_set_border_width(w: W, n: u32);
    pub fn gtk_box_new(v: i32, s: i32) -> W;
    pub fn gtk_box_pack_start(w: W, c: W, e: i32, f: i32, p: u32);
    pub fn gtk_widget_set_name(w: W, s: S);
    pub fn gtk_widget_set_sensitive(w: W, b: i32);
    pub fn gtk_widget_show_all(w: W);
    pub fn gtk_label_new(s: S) -> W;
    pub fn gtk_label_set_xalign(w: W, x: f32);
    pub fn gtk_label_set_text(w: W, s: S);
    pub fn gtk_label_set_line_wrap(w: W, v: i32);
    pub fn gtk_label_set_max_width_chars(w: W, v: i32);
    pub fn gtk_entry_new() -> W;
    pub fn gtk_entry_set_visibility(w: W, b: i32);
    pub fn gtk_entry_set_placeholder_text(w: W, s: S);
    pub fn gtk_entry_get_text(w: W) -> S;
    pub fn gtk_entry_set_text(w: W, s: S);
    pub fn gtk_check_button_new_with_label(s: S) -> W;
    pub fn gtk_toggle_button_get_active(w: W) -> i32;
    pub fn gtk_button_new_with_label(s: S) -> W;
    pub fn gtk_combo_box_text_new() -> W;
    pub fn gtk_combo_box_text_append_text(w: W, s: S);
    pub fn gtk_combo_box_set_active(w: W, i: i32);
    pub fn gtk_combo_box_get_active(w: W) -> i32;
    pub fn gtk_css_provider_new() -> W;
    pub fn gtk_css_provider_load_from_data(p: W, s: S, n: isize, e: W) -> i32;
    pub fn gtk_style_context_add_provider_for_screen(w: W, p: W, n: u32);
    pub fn gdk_screen_get_default() -> W;
    pub fn g_signal_connect_data(w: W, s: S, f: *const (), data: W, d: W, t: i32) -> u64;
    pub fn g_timeout_add(ms: u32, f: extern "C" fn(W) -> i32, data: W) -> u32;
}
#[link(name = "libcairo.so.2", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libX11.so.6", kind = "dylib", modifiers = "+verbatim")]
#[link(name = "libXcomposite.so.1", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn gtk_drawing_area_new() -> W;
    pub fn gtk_widget_queue_draw(w: W);
    pub fn gtk_widget_get_allocated_width(w: W) -> i32;
    pub fn gtk_widget_get_allocated_height(w: W) -> i32;
    pub fn gtk_widget_add_events(w: W, mask: i32);
    pub fn gtk_widget_set_size_request(w: W, x: i32, y: i32);
    pub fn gtk_widget_hide(w: W);
    pub fn gtk_widget_show(w: W);
    pub fn gtk_widget_set_visible(w: W, b: i32);
    pub fn gtk_widget_set_tooltip_text(w: W, s: S);
    pub fn gtk_button_set_label(w: W, s: S);
    pub fn gtk_combo_box_text_remove_all(w: W);
    pub fn gtk_toggle_button_set_active(w: W, i: i32);
    pub fn gtk_scale_new_with_range(o: i32, min: f64, max: f64, step: f64) -> W;
    pub fn gtk_scale_set_draw_value(w: W, b: i32);
    pub fn gtk_range_set_value(w: W, v: f64);
    pub fn gtk_range_get_value(w: W) -> f64;
    pub fn gtk_progress_bar_new() -> W;
    pub fn gtk_progress_bar_set_fraction(w: W, v: f64);
    pub fn gtk_popover_new(w: W) -> W;
    pub fn gtk_popover_popdown(w: W);
    pub fn gtk_popover_popup(w: W);
    pub fn gtk_widget_get_visible(w: W) -> i32;
    pub fn gtk_widget_set_halign(w: W, v: i32);
    pub fn gtk_widget_set_valign(w: W, v: i32);
    pub fn gtk_widget_set_hexpand(w: W, v: i32);
    pub fn gtk_widget_set_vexpand(w: W, v: i32);
    pub fn gtk_label_set_ellipsize(w: W, v: i32);
    pub fn gtk_button_set_always_show_image(w: W, b: i32);
    pub fn gtk_button_set_image(w: W, i: W);
    pub fn gtk_image_new_from_icon_name(s: S, size: i32) -> W;
    pub fn gtk_widget_get_window(w: W) -> W;
    pub fn gdk_x11_window_get_xid(w: W) -> u64;
    pub fn gdk_event_get_coords(e: W, x: *mut f64, y: *mut f64) -> i32;
    pub fn gdk_event_get_scroll_direction(e: W, d: *mut i32) -> i32;
    pub fn gdk_display_get_default() -> W;
    pub fn gdk_x11_display_get_xdisplay(d: W) -> W;
    pub fn gdk_x11_display_error_trap_push(d: W);
    pub fn gdk_x11_display_error_trap_pop(d: W) -> i32;
    pub fn XDefaultRootWindow(d: W) -> u64;
    pub fn XGetGeometry(
        d: W,
        id: u64,
        root: *mut u64,
        x: *mut i32,
        y: *mut i32,
        w: *mut u32,
        h: *mut u32,
        b: *mut u32,
        depth: *mut u32,
    ) -> i32;
    pub fn XGetImage(
        d: W,
        id: u64,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        mask: u64,
        fmt: i32,
    ) -> *mut XImage;
    pub fn XDestroyImage(im: *mut XImage) -> i32;
    pub fn XCompositeRedirectWindow(d: W, id: u64, mode: i32);
    pub fn XCompositeUnredirectWindow(d: W, id: u64, mode: i32);
    pub fn XCompositeNameWindowPixmap(d: W, id: u64) -> u64;
    pub fn XFreePixmap(d: W, id: u64) -> i32;
    pub fn cairo_image_surface_create_for_data(
        data: *mut u8,
        fmt: i32,
        w: i32,
        h: i32,
        stride: i32,
    ) -> W;
    pub fn cairo_create(s: W) -> W;
    pub fn cairo_destroy(c: W);
    pub fn cairo_surface_destroy(s: W);
    pub fn cairo_surface_flush(s: W);
    pub fn cairo_save(c: W);
    pub fn cairo_restore(c: W);
    pub fn cairo_scale(c: W, x: f64, y: f64);
    pub fn cairo_translate(c: W, x: f64, y: f64);
    pub fn cairo_set_source_surface(c: W, s: W, x: f64, y: f64);
    pub fn cairo_get_source(c: W) -> W;
    pub fn cairo_pattern_set_filter(p: W, i: i32);
    pub fn cairo_paint(c: W);
    pub fn cairo_set_source_rgb(c: W, r: f64, g: f64, b: f64);
    pub fn cairo_rectangle(c: W, x: f64, y: f64, w: f64, h: f64);
    pub fn cairo_set_line_width(c: W, n: f64);
    pub fn cairo_stroke(c: W);
    pub fn cairo_fill(c: W);
    pub fn cairo_clip(c: W);
    pub fn cairo_set_font_size(c: W, n: f64);
    pub fn cairo_move_to(c: W, x: f64, y: f64);
    pub fn cairo_show_text(c: W, t: S);
}
#[repr(C)]
pub struct XImage {
    pub width: i32,
    pub height: i32,
    pub offset: i32,
    pub format: i32,
    pub data: *mut u8,
    pub order: i32,
    pub unit: i32,
    pub bit: i32,
    pub pad: i32,
    pub depth: i32,
    pub stride: i32,
    pub bpp: i32,
}
