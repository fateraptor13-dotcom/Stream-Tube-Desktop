pub mod app;
pub mod app_icon;
pub mod cards;
pub mod glass;
pub(crate) mod history;
pub mod image_cache;
pub mod music;
pub mod opening;
pub mod pages;
pub mod pip;
pub mod slot;
pub mod transcript_menu;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod topbar_drag;
pub mod widgets;

use gpui_kit::*;
pub use gpui_kit::prelude::*;
use std::sync::Arc;

// ───────────────────────── palette ─────────────────────────

#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
    /// see-through panels over the blurred desktop
    pub glass: bool,
    pub bg: Hsla,
    pub surface: Hsla,
    pub surface2: Hsla,
    pub hover: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub text2: Hsla,
    pub text3: Hsla,
    pub accent: Hsla,
    pub link: Hsla,
    pub chip: Hsla,
    pub chip_active_bg: Hsla,
    pub chip_active_fg: Hsla,
    /// youtube.com's green for the "Members only" label
    pub members: Hsla,
}

impl Global for Pal {}

impl Pal {
    /// A button while it's held down: a step past `hover`, like youtube.com's
    /// press feedback.
    pub fn pressed(&self) -> Hsla {
        match (self.glass, self.dark) {
            (true, dark) => hsla(0., 0., dark as u8 as f32, 0.2),
            (_, true) => rgb(0x4a4a4a).into(),
            _ => rgb(0xd4d4d4).into(),
        }
    }

    /// The window's own background: a lit sheet over the blurred desktop with glass on.
    pub fn sheet(&self) -> Background {
        let (top, bottom) = match (self.glass, self.dark) {
            (false, _) => return self.bg.into(),
            (_, true) => (rgba(0x2c2e3694), rgba(0x101218b8)),
            _ => (rgba(0xffffffd9), rgba(0xe4e8f0b8)),
        };
        linear_gradient(195., linear_color_stop(top, 0.), linear_color_stop(bottom, 1.))
    }

    pub fn new(dark: bool, accent: u32, glass: bool) -> Self {
        let solid = Self::solid(dark, accent);
        if !glass {
            return solid;
        }
        // light tints on dark, dark tints on light; menus float over the page and
        // nothing blurs what is under them, so they stay nearly solid
        let tint = |a| hsla(0., 0., dark as u8 as f32, a);
        Self {
            glass,
            bg: if dark { hsla(0., 0., 0., 0.25) } else { hsla(0., 0., 1., 0.45) },
            surface: if dark { tint(0.06) } else { hsla(0., 0., 1., 0.5) },
            surface2: if dark { rgba(0x1a1b20f5).into() } else { rgba(0xfafafcf5).into() },
            hover: tint(0.12),
            border: tint(0.14),
            chip: tint(0.08),
            text2: if dark { rgb(0xc0c0c4).into() } else { rgb(0x4c4c52).into() },
            text3: if dark { rgb(0x98989e).into() } else { rgb(0x707076).into() },
            ..solid
        }
    }

    fn solid(dark: bool, accent: u32) -> Self {
        if dark {
            Self {
                dark,
                glass: false,
                bg: rgb(0x0f0f0f).into(),
                surface: rgb(0x212121).into(),
                surface2: rgb(0x282828).into(),
                hover: rgb(0x3a3a3a).into(),
                border: rgb(0x303030).into(),
                text: rgb(0xf1f1f1).into(),
                text2: rgb(0xaaaaaa).into(),
                text3: rgb(0x717171).into(),
                accent: rgb(accent).into(),
                link: rgb(0x3ea6ff).into(),
                chip: rgb(0x272727).into(),
                chip_active_bg: rgb(0xf1f1f1).into(),
                chip_active_fg: rgb(0x0f0f0f).into(),
                members: rgb(0x2ba640).into(),
            }
        } else {
            Self {
                dark,
                glass: false,
                bg: rgb(0xffffff).into(),
                surface: rgb(0xf2f2f2).into(),
                surface2: rgb(0xffffff).into(),
                hover: rgb(0xe5e5e5).into(),
                border: rgb(0xe0e0e0).into(),
                text: rgb(0x0f0f0f).into(),
                text2: rgb(0x606060).into(),
                text3: rgb(0x909090).into(),
                accent: rgb(accent).into(),
                link: rgb(0x065fd4).into(),
                chip: rgb(0xf2f2f2).into(),
                chip_active_bg: rgb(0x0f0f0f).into(),
                chip_active_fg: rgb(0xffffff).into(),
                members: rgb(0x2ba640).into(),
            }
        }
    }
}

pub fn pal(cx: &App) -> Pal {
    *cx.global::<Pal>()
}

pub fn rem_size_for_scale(scale: f32) -> Pixels {
    px(16.0 * scale.clamp(crate::store::UI_SCALE_MIN, crate::store::UI_SCALE_MAX))
}

pub fn ui_rem_size() -> Pixels {
    rem_size_for_scale(crate::store::settings_snapshot().ui_scale)
}

pub fn apply_theme(window: Option<&mut Window>, cx: &mut App) {
    let s = crate::store::settings_snapshot();
    let dark = match s.theme.as_str() {
        "light" => false,
        "system" => window.as_ref().map(|w| matches!(w.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark)).unwrap_or(true),
        _ => true,
    };
    let p = Pal::new(dark, s.accent, s.glass);
    cx.set_global(p);
    glass::sync(cx);
    cx.set_reduce_motion(s.motion_off);
    let rem = rem_size_for_scale(s.ui_scale);
    gpui_kit::component::Theme::change(
        if dark { gpui_kit::component::ThemeMode::Dark } else { gpui_kit::component::ThemeMode::Light },
        window,
        cx,
    );
    // text cursor, focus rings and selections follow the accent color; font_size follows
    // ui_scale so gpui-component's Root::render keeps rem_size steady on cached frames (#337)
    gpui_kit::component::Theme::update(cx, |t| {
        t.caret = p.accent;
        t.ring = p.accent;
        t.selection = p.accent.opacity(0.35);
        t.font_size = rem;
        if p.glass {
            // the app paints its own sheet; a solid one under it would hide the desktop
            t.background = transparent_black();
        }
    });
}

// ───────────────────────── motion ─────────────────────────
// The distances, scales and times follow BamboUI's animation clips (Apache-2.0,
// github.com/Scrakk-Team/bamboui, `animations/`), drawn here by GPUI.

/// The "BamboUI motion" setting.
pub fn motion() -> bool {
    let s = crate::store::settings_snapshot();
    s.bamboo_motion && !s.motion_off
}

/// How long an animation runs at the chosen speed; `base` is the normal one.
pub fn ms(base: u64) -> std::time::Duration {
    let percent = match crate::store::settings_snapshot().motion_speed {
        0 => 60,
        2 => 160,
        _ => 100,
    };
    std::time::Duration::from_millis(base * percent / 100)
}

/// Runs a little past the end and settles back (BamboUI's `out_back`).
pub fn out_back(t: f32) -> f32 {
    const C: f32 = 1.70158;
    let u = t - 1.;
    1. + (C + 1.) * u * u * u + C * u * u
}

/// How panels arrive: with a small bounce when the motion setting is on.
pub fn arrive() -> impl Fn(f32) -> f32 {
    let on = motion();
    move |t| if on { out_back(t) } else { ease_out_quint()(t) }
}

pub fn spring() -> SpringConfig {
    SpringConfig::new(420., 26., 1.)
}

/// A menu dropping into place, when the motion setting is on.
pub fn drop_in(el: impl IntoElement + Styled + 'static) -> AnyElement {
    if !motion() {
        return el.into_any_element();
    }
    el.with_animation(
        "drop-in",
        Animation::new(ms(220)).with_easing(out_back),
        |d, t| d.opacity(t.min(1.)).relative().top(px((1. - t) * -8.)),
    )
    .into_any_element()
}

/// Content redrawn with a value that springs from 0 to 1 while the pointer is over it.
/// Needs a parent with its own id.
#[derive(IntoElement)]
pub struct HoverSpring {
    /// covers its parent, so all of it reacts to the pointer
    pub fill: bool,
    pub build: Box<dyn FnOnce(f32) -> AnyElement>,
}

impl RenderOnce for HoverSpring {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let over = window.use_keyed_state("spring-over", cx, |_, _| false);
        let target = if *over.read(cx) { 1. } else { 0. };
        let build = self.build;
        div()
            .id("spring-area")
            .when(self.fill, |d| d.absolute().inset_0())
            .on_hover(move |on, _, cx| {
                let on = *on;
                over.update(cx, |over, cx| {
                    *over = on;
                    cx.notify();
                });
            })
            .child(
                div()
                    .when(self.fill, |d| d.size_full().flex().items_center().justify_center())
                    // without the bounce unless the motion setting asks for it
                    .with_spring("spring", SpringAnimation::new(if motion() { spring() } else { SpringConfig::new(520., 46., 1.) }).to(target), move |d, t| d.child(build(t))),
            )
    }
}

/// The light over a button, `t` of the way to hovered: it swells a little past the
/// button's edges, so the button looks bigger while nothing around it moves.
pub fn swell(t: f32, radius: impl Into<AbsoluteLength> + Clone, dark: bool) -> Div {
    let tint = |a: f32| hsla(0., 0., dark as u8 as f32, a * t.clamp(0., 1.));
    div()
        .absolute()
        .top(px(-2.5 * t))
        .bottom(px(-2.5 * t))
        .left(px(-2.5 * t))
        .right(px(-2.5 * t))
        .rounded(radius)
        .bg(tint(0.07))
        .border_1()
        .border_color(tint(0.20))
}

/// First child of a button with its own id: its hover light.
pub fn hover_swell(radius: AbsoluteLength, dark: bool) -> HoverSpring {
    HoverSpring { fill: true, build: Box::new(move |t| swell(t, radius, dark).into_any_element()) }
}

/// [`hover_swell`] in the colour `solid`.
fn hover_light(radius: AbsoluteLength, solid: Option<Hsla>, cx: &App) -> HoverSpring {
    let dark = pal(cx).dark;
    HoverSpring { fill: true, build: Box::new(move |t| swell(t, radius, dark).when_some(solid, |d, c| d.bg(c).border_0()).into_any_element()) }
}

/// A card that rises under the pointer, when the motion setting is on.
pub fn lift(id: impl Into<ElementId>, width: Pixels, card: impl IntoElement + 'static) -> AnyElement {
    if !motion() {
        return card.into_any_element();
    }
    let build = Box::new(|t: f32| div().relative().top(px(-4. * t)).child(card).into_any_element());
    div().id(id.into()).w(width).child(HoverSpring { fill: false, build }).into_any_element()
}

// ───────────────────────── icons ─────────────────────────

/// A Lucide icon. Give it a `text_color`: an svg paints only with its own colour
/// (it doesn't inherit the parent's), so one without stays invisible.
pub fn icon(name: &str) -> Svg {
    svg().path(SharedString::from(format!("icons/{name}.svg"))).flex_none().size_5()
}

// ───────────────────────── background work ─────────────────────────

/// Runs blocking work on a dedicated OS thread and returns a future for its result.
pub fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> impl std::future::Future<Output = T> {
    let (tx, rx) = futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    async move { rx.await.expect("worker thread panicked") }
}

// ───────────────────────── HTTP client for gpui img() ─────────────────────────

pub struct UreqHttp {
    ua: http_client::http::HeaderValue,
}

impl UreqHttp {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { ua: http_client::http::HeaderValue::from_static(crate::api::http::BROWSER_UA) })
    }
}

impl http_client::HttpClient for UreqHttp {
    fn user_agent(&self) -> Option<&http_client::http::HeaderValue> {
        Some(&self.ua)
    }

    fn proxy(&self) -> Option<&http_client::Url> {
        None
    }

    fn send(
        &self,
        req: http_client::Request<http_client::AsyncBody>,
    ) -> futures::future::BoxFuture<'static, anyhow::Result<http_client::Response<http_client::AsyncBody>>> {
        let uri = req.uri().to_string();
        Box::pin(async move {
            let bytes = blocking(move || crate::api::http::get_bytes(&uri, &[])).await?;
            Ok(http_client::Response::builder()
                .status(200)
                .body(http_client::AsyncBody::from(bytes))?)
        })
    }
}

// ───────────────────────── toasts ─────────────────────────

#[derive(Clone)]
pub struct Toast {
    pub id: u64,
    pub text: SharedString,
    pub action: Option<(SharedString, Arc<dyn Fn(&mut Window, &mut App)>)>,
    /// further buttons after `action`
    pub extra: Vec<(SharedString, Arc<dyn Fn(&mut Window, &mut App)>)>,
}

#[derive(Default)]
pub struct Toasts {
    pub items: Vec<Toast>,
    pub next: u64,
}

impl Global for Toasts {}

/// Opens a web link in the browser. Links from comments, descriptions and release
/// notes are untrusted, so only http(s) goes to the system: never files, network
/// shares or other programs' URL schemes.
pub fn open_web(url: &str) {
    if is_web_url(url) {
        let _ = open::that(url.trim());
    }
}

pub fn is_web_url(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    (u.starts_with("https://") || u.starts_with("http://")) && !u.contains(char::is_whitespace)
}

pub fn toast(cx: &mut App, text: impl Into<SharedString>) {
    toast_with_action(cx, text, None);
}

pub fn toast_with_action(
    cx: &mut App,
    text: impl Into<SharedString>,
    action: Option<(SharedString, Arc<dyn Fn(&mut Window, &mut App)>)>,
) {
    toast_with_actions(cx, text, action.into_iter().collect());
}

pub fn toast_with_actions(cx: &mut App, text: impl Into<SharedString>, actions: Vec<(SharedString, Arc<dyn Fn(&mut Window, &mut App)>)>) {
    toast_with_actions_for(cx, text, actions, std::time::Duration::from_secs(4));
}

/// Like `toast_with_actions`, with its own lifetime: a longer one keeps an Undo
/// reachable for as long as the hide it reverses.
pub fn toast_with_actions_for(
    cx: &mut App,
    text: impl Into<SharedString>,
    mut actions: Vec<(SharedString, Arc<dyn Fn(&mut Window, &mut App)>)>,
    life: std::time::Duration,
) {
    let action = if actions.is_empty() { None } else { Some(actions.remove(0)) };
    let t = cx.default_global::<Toasts>();
    t.next += 1;
    let id = t.next;
    t.items.push(Toast { id, text: text.into(), action, extra: actions });
    if t.items.len() > 4 {
        t.items.remove(0);
    }
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(life).await;
        let _ = cx.update(|cx| {
            cx.default_global::<Toasts>().items.retain(|x| x.id != id);
            cx.refresh_windows();
        });
    })
    .detach();
}

// ───────────────────────── small builders ─────────────────────────

pub fn scaled(glyph: Svg, scale: f32) -> Svg {
    glyph.with_transformation(Transformation::scale(size(scale, scale)))
}

/// Circular icon button (YouTube style).
pub fn icon_button(id: impl Into<ElementId>, name: &str, cx: &App) -> Stateful<Div> {
    let p = pal(cx);
    div()
        .id(id.into())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size_10()
        .rounded_full()
        .cursor_pointer()
        .text_color(p.text)
        .hover(move |s| s.bg(p.hover))
        .active(move |s| s.bg(p.pressed()))
        .child({
            let glyph = icon(name).text_color(p.text);
            let most = if motion() { 0.16 } else { 0.1 };
            HoverSpring { fill: true, build: Box::new(move |t| scaled(glyph, 1. + most * t).into_any_element()) }
        })
}

/// Text button with optional icon; its shape shows only under the pointer.
pub fn pill(id: impl Into<ElementId>, icon_name: Option<&str>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let p = pal(cx);
    let label: SharedString = label.into();
    let translated = crate::i18n::t(&label);
    let label = if translated != label.as_ref() { SharedString::from(translated.to_owned()) } else { label };
    div()
        .id(id.into())
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h_9()
        .px_4()
        .rounded_full()
        .cursor_pointer()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text)
        .active(move |s| s.bg(p.pressed()))
        .relative()
        .child(hover_light(px(999.).into(), None, cx))
        .when_some(icon_name.map(str::to_string), |d, n| d.child(icon(&n).size_4().text_color(p.text)))
        .when(!label.is_empty(), |d| d.child(label))
}

/// One word of a tab row; a thin line marks the picked one.
pub fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, active: bool, cx: &App) -> Stateful<Div> {
    let p = pal(cx);
    div()
        .id(id.into())
        .flex_none()
        .px_3()
        .py_1p5()
        .rounded_lg()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .text_color(if active { p.text } else { p.text2 })
        .hover(move |s| s.text_color(p.text))
        .active(move |s| s.bg(p.pressed()))
        .relative()
        .child(hover_swell(rems(0.5).into(), p.dark))
        .child(label.into())
        .when(active, |d| d.child(div().absolute().bottom_0().left_3().right_3().h(px(2.)).rounded_full().bg(p.text)))
}

pub fn spinner(cx: &App) -> impl IntoElement {
    let p = pal(cx);
    div()
        .flex()
        .w_full()
        .justify_center()
        .py_8()
        .child(
            icon("loader-circle")
                .size_8()
                .text_color(p.text2)
                .with_animation(
                    "spin",
                    Animation::new(std::time::Duration::from_millis(900)).repeat().with_max_fps(20.0),
                    |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
                ),
        )
}

pub fn localize_placeholder(
    input: &Entity<gpui_kit::component::input::InputState>,
    source: &'static str,
    window: &mut Window,
    cx: &mut App,
) {
    let text = crate::i18n::t(source);
    if input.read(cx).presentation().placeholder().as_ref() != text {
        input.update(cx, |state, cx| state.set_placeholder(text, window, cx));
    }
}

pub fn empty_state(icon_name: &str, title: &str, subtitle: &str, cx: &App) -> Div {
    let p = pal(cx);
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .py_20()
        .w_full()
        .child(icon(icon_name).size_16().text_color(p.text3))
        .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child(crate::i18n::t(title).to_string()))
        .child(div().text_sm().text_color(p.text2).max_w(px(480.)).text_center().child(subtitle.to_string()))
}

pub fn error_state(err: &str, cx: &App) -> Div {
    empty_state("circle-alert", "Something went wrong", &friendly_error(err), cx)
}

pub fn incognito_state(subtitle: &str, cx: &App) -> Div {
    div()
        .size_full()
        .p_6()
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(empty_state("incognito", "You're incognito", crate::i18n::t(subtitle), cx))
                .child(
                    pill("incognito-off-page", Some("incognito"), "Turn off Incognito", cx)
                        .on_click(|_, _, cx| crate::ui::app::set_incognito(false, cx)),
                ),
        )
}

/// One readable line instead of raw HTTP bodies or error chains.
pub fn friendly_error(err: &str) -> String {
    use crate::i18n::{t, tf};
    let lower = err.to_ascii_lowercase();
    let status = lower
        .split("http ")
        .nth(1)
        .and_then(|r| r.get(..3))
        .and_then(|c| c.parse::<u16>().ok());
    match status {
        Some(404) => return t("This page isn't available.").into(),
        Some(429) => return t("YouTube is rate limiting requests. Try again in a minute.").into(),
        Some(s) if (400..500).contains(&s) => return tf!("YouTube rejected the request (HTTP {0}).", s),
        Some(s) if s >= 500 => return tf!("YouTube had a problem (HTTP {0}). Try again.", s),
        _ => {}
    }
    if ["dns", "timed out", "timeout", "connect", "network", "resolve"].iter().any(|k| lower.contains(k)) {
        return t("Couldn't reach YouTube. Check your connection.").into();
    }
    if lower.contains("recording is not available") {
        return t("This live stream has ended and its recording isn't available.").into();
    }
    if lower.contains("premieres in") || lower.contains("live event will begin") {
        return t("This hasn't started yet.").into();
    }
    if lower.contains("members-only") || lower.contains("join this channel") {
        return t("This video is for channel members only.").into();
    }
    if lower.contains("private video") {
        return t("This video is private.").into();
    }
    if lower.contains("playback stopped before the end of the video") {
        return t("Playback stopped before the end of the video.").into();
    }
    let line = err.lines().next().unwrap_or(err).trim();
    // which YouTube client failed is a detail, not news
    let line = ["visionOS: ", "Android VR: ", "Innertube: ", "yt-dlp: "]
        .iter()
        .fold(line, |l, p| l.strip_prefix(p).unwrap_or(l));
    if line.chars().count() > 160 { format!("{}…", line.chars().take(160).collect::<String>()) } else { line.to_string() }
}

/// Scale each thumbnail's usual corner radius by the user's selected size.
pub(crate) fn thumbnail_corner_scale() -> f32 {
    crate::store::settings_snapshot().thumb_radius / 12.0
}

/// Marks a comment the creator hearted the way youtube.com does: their picture with a
/// small heart on it. Just the heart when there is no picture to show.
pub fn creator_heart(creator: Option<(Option<String>, String)>, cx: &App) -> AnyElement {
    let red = rgb(0xff0033);
    let picture = creator.filter(|(url, _)| url.as_ref().is_some_and(|u| !u.is_empty()) && !crate::store::settings_snapshot().hide_channel_avatars);
    let Some((url, name)) = picture else {
        return icon("heart-fill").size_4().text_color(red).into_any_element();
    };
    let p = pal(cx);
    div()
        .relative()
        .flex_none()
        .size(px(20.))
        .mr_1()
        .child(avatar(url.as_deref(), px(20.), &name, cx))
        .child(
            div()
                .absolute()
                .right(px(-5.))
                .bottom(px(-3.))
                .size(px(14.))
                .rounded_full()
                .bg(p.bg)
                .flex()
                .items_center()
                .justify_center()
                .child(icon("heart-fill").size(px(11.)).text_color(red)),
        )
        .into_any_element()
}

pub fn avatar(url: Option<&str>, size: Pixels, name: &str, cx: &App) -> AnyElement {
    let p = pal(cx);
    if crate::store::settings_snapshot().hide_channel_avatars {
        return div().size(size).flex_none().into_any_element();
    }
    match url {
        Some(u) if !u.is_empty() => img(SharedString::from(crate::api::json::limit_avatar(u))).lazy()
            .size(size)
            .flex_none()
            .rounded_full()
            .object_fit(ObjectFit::Cover)
            .with_fallback({
                let n = name.chars().next().unwrap_or('?').to_uppercase().to_string();
                move || div().size_full().rounded_full().bg(rgb(0x5c6bc0)).flex().items_center().justify_center().text_color(white()).child(n.clone()).into_any_element()
            })
            .into_any_element(),
        _ => div()
            .size(size)
            .flex_none()
            .rounded_full()
            .bg(p.hover)
            .flex()
            .items_center()
            .justify_center()
            .text_color(p.text)
            .child(name.chars().next().unwrap_or('?').to_uppercase().to_string())
            .into_any_element(),
    }
}

pub fn copy_to_clipboard(text: String, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    toast(cx, crate::i18n::t("Link copied to clipboard"));
}

pub fn copy_text_to_clipboard(text: String, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    toast(cx, crate::i18n::t("Copied to clipboard"));
}

/// The MethodTube app logo.
pub fn logo(size: Pixels) -> Img {
    img("brand/logo.svg").size(size).flex_none()
}

/// "MethodTube" wordmark next to the logo, fading from grey to the theme's text colour.
pub fn wordmark(cx: &App) -> Div {
    const NAME: &str = "MethodTube";
    let p = pal(cx);
    let grey: Hsla = rgb(0x808080).into();
    let end = if p.dark { white() } else { p.text };
    // text takes no gradient fill, so each letter gets its own shade
    let shades = (0..NAME.len()).map(|i| {
        let l = grey.l + (end.l - grey.l) * i as f32 / (NAME.len() - 1) as f32;
        (i..i + 1, HighlightStyle::color(hsla(0., 0., l, 1.)))
    });
    div().text_lg().font_weight(FontWeight::BOLD).child(StyledText::new(NAME).with_highlights(shades))
}

#[cfg(test)]
mod tests {
    use super::{out_back, rem_size_for_scale};
    use gpui_kit::px;

    #[test]
    fn out_back_overshoots_and_lands_exactly() {
        assert!(out_back(0.).abs() < 1e-5);
        assert_eq!(out_back(1.), 1.);
        assert!(out_back(0.7) > 1. && out_back(0.7) < 1.12);
    }

    #[test]
    fn rem_size_clamps_and_scales_base_16() {
        assert_eq!(rem_size_for_scale(0.25), px(8.0));
        assert_eq!(rem_size_for_scale(0.5), px(8.0));
        assert_eq!(rem_size_for_scale(0.9), px(14.4));
        assert_eq!(rem_size_for_scale(1.0), px(16.0));
        assert_eq!(rem_size_for_scale(1.25), px(20.0));
        assert_eq!(rem_size_for_scale(2.0), px(24.0));
    }
}
