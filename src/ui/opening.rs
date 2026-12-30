//! Opening a video: its thumbnail grows out of the card into the player's place.
use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone)]
struct Opening {
    url: SharedString,
    from: Bounds<Pixels>,
    since: Option<Instant>,
}

thread_local! {
    /// the thumbnails drawn on this page, by video id
    static CARDS: RefCell<HashMap<String, (SharedString, Bounds<Pixels>)>> = RefCell::new(HashMap::new());
    static NOW: RefCell<Option<Opening>> = const { RefCell::new(None) };
}

/// Placed inside every thumbnail: records where it is.
pub fn mark(id: &str, url: &str) -> impl IntoElement {
    let (id, url) = (id.to_string(), SharedString::from(url.to_string()));
    canvas(
        move |b, window, _| {
            CARDS.with_borrow_mut(|c| {
                if b.intersects(&window.content_mask().bounds) {
                    c.insert(id, (url, b));
                } else {
                    c.remove(&id);
                }
            })
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// Another page opens; `video` is the one it plays, if any.
pub fn start(video: Option<&str>) {
    let card = CARDS.with_borrow_mut(|c| {
        let card = video.and_then(|id| c.remove(id));
        c.clear();
        card
    });
    NOW.set(card.map(|(url, from)| Opening { url, from, since: None }));
}

/// The growing thumbnail, while there is one.
pub fn overlay(window: &mut Window, cx: &App) -> Option<AnyElement> {
    let o = NOW.with_borrow_mut(|now| {
        let o = now.as_mut()?;
        o.since.get_or_insert_with(Instant::now);
        Some(o.clone())
    })?;
    let ms = |base| super::ms(base).as_secs_f32();
    let (grow, fade) = (ms(320), ms(140));
    let t = o.since?.elapsed().as_secs_f32();
    if t >= grow + fade || cx.reduce_motion() {
        NOW.set(None);
        return None;
    }
    window.request_animation_frame();
    let picture = img(o.url).size_full().rounded(px(12.)).object_fit(ObjectFit::Cover);
    let slot = cx.global::<crate::ui::slot::PlayerSlot>().0.clone();
    let clip = cx.global::<crate::ui::slot::PageClip>().0.clone();
    let picture = div().size_full().opacity(1. - ((t - grow) / fade).clamp(0., 1.)).child(picture);
    Some(crate::ui::slot::SlotFollower::with_slot(slot, picture).from(o.from, ease_out_quint()((t / grow).min(1.))).clip(clip).into_any_element())
}

pub(super) fn between(a: Bounds<Pixels>, b: Bounds<Pixels>, t: f32) -> Bounds<Pixels> {
    let mix = |a: Pixels, b: Pixels| a + (b - a) * t;
    Bounds {
        origin: point(mix(a.origin.x, b.origin.x), mix(a.origin.y, b.origin.y)),
        size: size(mix(a.size.width, b.size.width), mix(a.size.height, b.size.height)),
    }
}

#[cfg(test)]
mod tests {
    use super::between;
    use gpui_kit::{Bounds, point, px, size};

    #[test]
    fn grows_from_the_card_to_the_player() {
        let at = |x, y, w, h| Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) };
        let (card, player) = (at(10., 20., 100., 50.), at(30., 0., 300., 150.));
        assert_eq!(between(card, player, 0.), card);
        assert_eq!(between(card, player, 1.), player);
        assert_eq!(between(card, player, 0.5), at(20., 10., 200., 100.));
    }
}
