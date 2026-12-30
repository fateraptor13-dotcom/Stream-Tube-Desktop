//! The "Liquid 3D" glass look, drawn by `Window::paint_lens` (a Stream Tube patch).
//! Normally the panes are see-through light and tint over what Windows shows, blurred,
//! behind the window. With the wallpaper setting they bend a picture of the desktop,
//! taken when that is turned on and when the window is used again.
use super::*;
use std::time::{Duration, Instant};

/// Tint names and swatch colours; the shader's `LENS_TINTS` holds the same list.
pub const TINTS: &[(&str, u32)] = &[
    ("Crystal clear", 0xd8dce4),
    ("Azure blue", 0x2f7df6),
    ("Cyber violet", 0x8b4df0),
    ("Emerald mint", 0x18b981),
    ("Midnight smoked", 0x1a1d29),
    ("Rose quartz", 0xf0719d),
    ("Amber glow", 0xf59a23),
    ("Deep ocean", 0x0b5d8a),
];

/// One-click looks: name, frost, refraction, tint.
pub const STYLES: &[(&str, u32, u32, u32)] = &[
    ("Crystal", 15, 100, 0),
    ("Deep frost", 80, 50, 0),
    ("Smoked", 35, 70, 4),
    ("Lagoon", 25, 90, 7),
    ("Blush", 30, 80, 5),
    ("Aura", 25, 100, 2),
];

struct Shot {
    image: Arc<RenderImage>,
    /// what the picture shows, in screen pixels: x, y, width, height
    area: [f32; 4],
}

#[derive(Default)]
struct Glass {
    on: bool,
    dark: bool,
    frost: u32,
    refraction: u32,
    tint: u32,
    wallpaper: bool,
    /// one clear pixel: what the see-through panes are drawn with
    blank: Option<Arc<RenderImage>>,
    shot: Option<Shot>,
    taken: Option<Instant>,
    taking: bool,
}

impl Global for Glass {}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// the window's own background: flat
    Back = 0,
    /// a panel with a bright, bending rim
    Pane = 1,
    /// only the rim, so what is under a button's middle stays visible
    Rim = 2,
    /// a panel over the page; Windows can't blur the page itself, so it is nearly solid
    Float = 3,
}

/// Follows the settings: takes a picture when the look needs a new one.
pub fn sync(cx: &mut App) {
    let s = crate::store::settings_snapshot();
    let dark = pal(cx).dark;
    let g = cx.default_global::<Glass>();
    let refrost = g.frost != s.glass_frost;
    (g.dark, g.frost, g.refraction, g.tint, g.wallpaper) = (dark, s.glass_frost, s.glass_refraction, s.glass_tint, s.glass_wallpaper);
    g.on = cfg!(windows) && s.glass && s.glass_liquid;
    if g.on && g.blank.is_none() {
        g.blank = Some(Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(image::RgbaImage::new(1, 1))])));
    }
    if !g.on || !g.wallpaper {
        if let Some(old) = g.shot.take() {
            cx.drop_image(old.image, None);
        }
    } else if g.shot.is_none() || refrost {
        take(cx);
    }
}

/// Shows a refraction value while its slider moves, before it is saved.
pub fn preview_refraction(v: u32, cx: &mut App) {
    cx.default_global::<Glass>().refraction = v;
    cx.refresh_windows();
}

/// A new picture when the window is used again: the wallpaper may have changed.
pub fn refresh(cx: &mut App) {
    let g = cx.default_global::<Glass>();
    if g.on && g.wallpaper && g.taken.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) {
        take(cx);
    }
}

fn take(cx: &mut App) {
    let g = cx.default_global::<Glass>();
    if std::mem::replace(&mut g.taking, true) {
        return;
    }
    g.taken = Some(Instant::now());
    let frost = g.frost;
    cx.spawn(async move |cx| {
        let shot = blocking(move || desktop::picture(frost)).await;
        let _ = cx.update(|cx| {
            let g = cx.default_global::<Glass>();
            g.taking = false;
            if !g.on || !g.wallpaper {
                return;
            }
            // the slider moved while this one was made
            let stale = g.frost != frost;
            if let Some((image, area)) = shot
                && let Some(old) = g.shot.replace(Shot { image, area })
            {
                cx.drop_image(old.image, None);
            }
            if stale {
                take(cx);
            }
            // the window switches between its own blur and this picture
            let p = pal(cx);
            cx.set_global(p);
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Whether the look is on and can be drawn (without a wallpaper picture, the frosted look shows).
pub fn active(cx: &App) -> bool {
    cx.try_global::<Glass>().is_some_and(|g| g.on && (!g.wallpaper || g.shot.is_some()))
}

/// What Windows shows through the window while the glass look is on.
pub fn backdrop(cx: &App) -> WindowBackgroundAppearance {
    match cx.try_global::<Glass>() {
        Some(g) if active(cx) && g.wallpaper => WindowBackgroundAppearance::Opaque,
        // fully clear: not even a blur
        Some(g) if active(cx) && g.frost == 0 => WindowBackgroundAppearance::Transparent,
        _ => WindowBackgroundAppearance::Blurred,
    }
}

/// Whether the panes show the part of the desktop the window is over.
pub fn follows_window(cx: &App) -> bool {
    active(cx) && cx.global::<Glass>().wallpaper
}

/// `solid`, or nothing where a pane is drawn instead.
pub fn fill(solid: impl Into<Background>, cx: &App) -> Background {
    if active(cx) { transparent_black().into() } else { solid.into() }
}

/// Fills its parent with glass; put it first, below the parent's other children.
pub fn pane(kind: Kind, radius: impl Into<AbsoluteLength>, cx: &App) -> Option<AnyElement> {
    let radius = radius.into();
    active(cx).then(|| {
        canvas(|_, _, _| {}, move |b, _, window, cx| paint(b, kind, radius, window, cx)).absolute().inset_0().size_full().into_any_element()
    })
}

/// `el` with a pane behind it, for parts that scroll (a pane inside would scroll along).
pub fn behind(el: impl IntoElement, radius: impl Into<AbsoluteLength>, cx: &App) -> Div {
    div().relative().children(pane(Kind::Float, radius, cx)).child(el)
}

/// The shader's settings in one number; never 0, which means a plain picture.
/// `see_through` holds the frost when there is no picture to bend.
fn pack(kind: Kind, dark: bool, refraction: u32, tint: u32, radius: f32, see_through: Option<u32>) -> u32 {
    let bend = refraction.min(100) * 255 / 100;
    let tint = if (tint as usize) < TINTS.len() { tint } else { 0 };
    bend | (radius.clamp(0., 255.) as u32) << 8 | tint << 16 | (!dark as u32) << 19 | (kind as u32) << 20 | see_through.map_or(0, |frost| 1 << 23 | frost.min(100) << 24) | 1 << 31
}

#[cfg(windows)]
fn paint(bounds: Bounds<Pixels>, kind: Kind, radius: AbsoluteLength, window: &mut Window, cx: &mut App) {
    let Some(g) = cx.try_global::<Glass>() else { return };
    let radius = f32::from(radius.to_pixels(window.rem_size())) * window.scale_factor();
    let params = |see_through| pack(kind, g.dark, g.refraction, g.tint, radius, see_through);
    let _ = if g.wallpaper {
        let (Some(shot), Some((x, y))) = (&g.shot, desktop::origin(window)) else { return };
        let [ax, ay, w, h] = shot.area;
        window.paint_lens(bounds, [ax - x, ay - y, w, h], shot.image.clone(), params(None))
    } else {
        let Some(blank) = g.blank.clone() else { return };
        window.paint_lens(bounds, [0., 0., 1., 1.], blank, params(Some(g.frost)))
    };
}

#[cfg(not(windows))]
fn paint(_: Bounds<Pixels>, _: Kind, _: AbsoluteLength, _: &mut Window, _: &mut App) {}

#[cfg(not(windows))]
mod desktop {
    use super::*;
    pub fn picture(_: u32) -> Option<(Arc<RenderImage>, [f32; 4])> {
        None
    }
}

#[cfg(windows)]
mod desktop {
    use super::*;
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Default)]
    struct Rect(i32, i32, i32, i32);

    #[repr(C)]
    #[derive(Default)]
    struct BitmapInfo {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bits: u16,
        compression: u32,
        rest: [u32; 6],
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowExW(parent: isize, after: isize, class: *const u16, title: *const u16) -> isize;
        fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
        fn ClientToScreen(hwnd: isize, point: *mut [i32; 2]) -> i32;
        fn PrintWindow(hwnd: isize, dc: isize, flags: u32) -> i32;
        fn GetDC(hwnd: isize) -> isize;
        fn ReleaseDC(hwnd: isize, dc: isize) -> i32;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateCompatibleDC(dc: isize) -> isize;
        fn CreateDIBSection(dc: isize, info: *const BitmapInfo, usage: u32, bits: *mut *mut c_void, section: isize, offset: u32) -> isize;
        fn SelectObject(dc: isize, object: isize) -> isize;
        fn DeleteObject(object: isize) -> i32;
        fn DeleteDC(dc: isize) -> i32;
        fn GdiFlush() -> i32;
    }

    /// Where the window's content starts on the screen.
    pub fn origin(window: &Window) -> Option<(f32, f32)> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let RawWindowHandle::Win32(w) = HasWindowHandle::window_handle(window).ok()?.as_raw() else { return None };
        let mut p = [0; 2];
        (unsafe { ClientToScreen(w.hwnd.get(), &mut p) } != 0).then_some((p[0] as f32, p[1] as f32))
    }

    /// The desktop at half size, blurred by `frost` (0–100), and the screen area it covers.
    pub fn picture(frost: u32) -> Option<(Arc<RenderImage>, [f32; 4])> {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (progman, worker) = (wide("Progman"), wide("WorkerW"));
        let shell = unsafe { FindWindowExW(0, 0, progman.as_ptr(), std::ptr::null()) };
        if shell == 0 {
            return None;
        }
        // the wallpaper's own window where there is one; the shell's shows the icons too
        let wallpaper = unsafe { FindWindowExW(shell, 0, worker.as_ptr(), std::ptr::null()) };
        let (full, area) = [wallpaper, shell].into_iter().filter(|h| *h != 0).find_map(print)?;
        let (w, h) = ((full.width() / 2).max(1), (full.height() / 2).max(1));
        let small = image::imageops::thumbnail(&full, w, h);
        let small = if frost == 0 { small } else { image::imageops::fast_blur(&small, frost.min(100) as f32 * 0.24) };
        Some((Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(small)])), area))
    }

    /// A window's picture (blue first, as GPUI wants it); None when it comes out one flat colour.
    fn print(hwnd: isize) -> Option<(image::RgbaImage, [f32; 4])> {
        let mut r = Rect::default();
        if unsafe { GetWindowRect(hwnd, &mut r) } == 0 {
            return None;
        }
        let (w, h) = (r.2 - r.0, r.3 - r.1);
        if !(2..=32768).contains(&w) || !(2..=32768).contains(&h) {
            return None;
        }
        let info = BitmapInfo { size: size_of::<BitmapInfo>() as u32, width: w, height: -h, planes: 1, bits: 32, ..Default::default() };
        let mut pixels: Option<Vec<u8>> = None;
        unsafe {
            let screen = GetDC(0);
            let dc = CreateCompatibleDC(screen);
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, 0, &mut bits, 0, 0);
            if bitmap != 0 && !bits.is_null() {
                let old = SelectObject(dc, bitmap);
                const PW_RENDERFULLCONTENT: u32 = 2;
                if PrintWindow(hwnd, dc, PW_RENDERFULLCONTENT) != 0 {
                    GdiFlush();
                    pixels = Some(std::slice::from_raw_parts(bits as *const u8, w as usize * h as usize * 4).to_vec());
                }
                SelectObject(dc, old);
            }
            if bitmap != 0 {
                DeleteObject(bitmap);
            }
            DeleteDC(dc);
            ReleaseDC(0, screen);
        }
        let mut pixels = pixels?;
        let first = [pixels[0], pixels[1], pixels[2]];
        if pixels.chunks_exact(4).step_by(997).all(|p| p[..3] == first) {
            return None;
        }
        pixels.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
        let area = [r.0 as f32, r.1 as f32, w as f32, h as f32];
        Some((image::RgbaImage::from_raw(w as u32, h as u32, pixels)?, area))
    }
}

// ───────────────────────── the bead ─────────────────────────
// A drop of glass behind the sidebar row under the pointer. Its two edges follow
// with different springs, so it stretches on the way and pulls itself together.

thread_local! {
    /// the list's top on screen, and the row under the pointer relative to it
    static LIST: std::cell::Cell<Pixels> = const { std::cell::Cell::new(px(0.)) };
    static ROW: std::cell::Cell<Option<(Pixels, Pixels)>> = const { std::cell::Cell::new(None) };
    static SEEN: std::cell::Cell<Option<(Pixels, Pixels)>> = const { std::cell::Cell::new(None) };
}

/// Notes the row it is in when the pointer is over it.
pub fn bead_row() -> impl IntoElement {
    canvas(
        |b, window, _| {
            let mouse = window.mouse_position();
            if b.contains(&mouse) && window.content_mask().bounds.contains(&mouse) {
                SEEN.set(Some((b.top() - LIST.get(), b.size.height)));
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// The first child of a scrolling list whose rows hold a `bead_row`.
pub fn bead(cx: &App) -> AnyElement {
    let top = canvas(
        |b, _, _| {
            LIST.set(b.top());
            SEEN.set(None);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_0();
    let list = div().absolute().top_0().left(px(6.)).right(px(6.)).child(top);
    let Some((y, h)) = ROW.get() else { return list.into_any_element() };
    let glass = pane(Kind::Pane, px(12.), cx);
    let edge = |stiffness, damping| SpringAnimation::new(SpringConfig::new(stiffness, damping, 1.)).to(f32::from(y));
    let (lead, trail) = (edge(520., 34.), edge(210., 21.));
    list.child(div().absolute().top_0().left_0().w_full().with_spring("bead-lead", lead, move |d, a| {
        d.child(div().absolute().top_0().left_0().w_full().with_spring("bead-trail", trail, move |d, b| {
            // thinner while stretched, as if it kept its volume
            let slim = ((a - b).abs() * 0.05).min(5.);
            d.top(px(a.min(b) - 2.)).h(px((a - b).abs() + 4.) + h).px(px(slim)).child(div().relative().size_full().children(glass))
        }))
    }))
    .into_any_element()
}

/// The list's last child: draws again when the pointer reached another row.
pub fn bead_end() -> impl IntoElement {
    canvas(
        |_, window, cx| {
            if ROW.replace(SEEN.get()) != SEEN.get() {
                // only the menu's view: a window refresh would draw the whole page again
                cx.notify(window.current_view());
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}

#[cfg(test)]
mod tests {
    use super::{Kind, STYLES, TINTS, pack};

    #[test]
    fn lens_settings_stay_in_their_own_bits() {
        let v = pack(Kind::Rim, false, 250, 7, 999., None);
        assert_eq!((v & 255, v >> 8 & 255, v >> 16 & 7, v >> 19 & 1, v >> 20 & 3), (255, 255, 7, 1, 2));
        let v = pack(Kind::Float, true, 0, 0, 0., Some(100));
        assert_eq!((v >> 20 & 3, v >> 23 & 1, v >> 24 & 127, v >> 31), (3, 1, 100, 1));
        // a tint from a newer or edited settings file, and never 0
        assert_eq!(pack(Kind::Back, true, 0, 99, 0., None), 1 << 31);
        assert!(STYLES.iter().all(|s| s.1 <= 100 && s.2 <= 100 && (s.3 as usize) < TINTS.len()));
    }
}
