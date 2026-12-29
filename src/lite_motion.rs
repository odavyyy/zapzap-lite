//! ZapZap Lite's own movement: messages that pop in, pages that rise into
//! place, reactions that jump. Everything is short, happens once, and stops
//! asking for frames as soon as it rests. Only the drawing moves: what can be
//! clicked is in its final place from the first frame.

use egui::emath::TSTransform;
use egui::{Context, Id, Pos2, Rect, Ui, Vec2, layers::ShapeIdx, vec2};

/// How long egui's own animations take when everything moves.
pub const FULL_TIME: f32 = 0.2;

/// Whether things move at all, which only the full choice asks for.
pub fn on(ctx: &Context) -> bool {
    ctx.global_style().animation_time >= FULL_TIME
}

/// Slows into place.
pub fn ease(part: f32) -> f32 {
    1.0 - (1.0 - part.clamp(0.0, 1.0)).powi(3)
}

/// Goes a little past its place and settles back.
pub fn spring(part: f32) -> f32 {
    let left = part.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * left.powi(3) + 1.7 * left.powi(2)
}

/// How far, from 0 to 1, something is into a movement of `time` seconds that
/// started at `since`; `None` once it rests.
fn progress(ctx: &Context, since: f64, time: f32) -> Option<f32> {
    let part = (ctx.input(|input| input.time) - since) as f32 / time;
    if part >= 1.0 {
        return None;
    }
    ctx.request_repaint();
    Some(part.max(0.0))
}

/// The movement of something that starts when `key` changes. What is seen for
/// the first time is simply there.
pub fn changed(ctx: &Context, id: Id, key: u64, time: f32) -> Option<f32> {
    let now = ctx.input(|input| input.time);
    let since = ctx.data_mut(|data| {
        let (last, since) = data.get_temp_mut_or_insert_with(id, || (key, f64::NEG_INFINITY));
        if *last != key {
            (*last, *since) = (key, now);
        }
        *since
    });
    if since == f64::NEG_INFINITY || !on(ctx) {
        return None;
    }
    progress(ctx, since, time)
}

/// The movement of something that starts whenever it comes into view.
pub fn appeared(ctx: &Context, id: Id, time: f32) -> Option<f32> {
    let (now, frame) = (ctx.input(|input| input.time), ctx.cumulative_frame_nr());
    let since = ctx.data_mut(|data| {
        let (seen, since) = data.get_temp_mut_or_insert_with(id, || (frame, now));
        if frame > *seen + 1 {
            *since = now;
        }
        *seen = frame;
        *since
    });
    if !on(ctx) {
        return None;
    }
    progress(ctx, since, time)
}

/// A message counts as new for this many seconds.
const FRESH: i64 = 3;
/// How long a new message takes to settle.
const ARRIVAL: f32 = 0.36;

/// How far a message that just came in or went out is into appearing.
pub fn arrival(ctx: &Context, id: Id, timestamp: i64) -> Option<f32> {
    if !on(ctx) || crate::util::now() - timestamp > FRESH {
        return None;
    }
    let now = ctx.input(|input| input.time);
    let since = ctx.data_mut(|data| *data.get_temp_mut_or_insert_with(id.with("arrival"), || now));
    progress(ctx, since, ARRIVAL)
}

/// Draws with `opacity`, then moves what was drawn. Its clip stays, so
/// nothing leaves the pane it belongs to.
pub fn moved<R>(
    ui: &mut Ui,
    opacity: f32,
    draw: impl FnOnce(&mut Ui) -> R,
    place: impl FnOnce(&R) -> TSTransform,
) -> R {
    let layer = ui.layer_id();
    let next = |ctx: &Context| ctx.graphics_mut(|graphics| graphics.entry(layer).next_idx());
    let start = next(ui.ctx());
    let before = ui.opacity();
    ui.multiply_opacity(opacity.clamp(0.0, 1.0));
    let drawn = draw(ui);
    ui.set_opacity(before);
    let transform = place(&drawn);
    let end = next(ui.ctx());
    ui.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(layer);
        for index in start.0..end.0 {
            list.mutate_shape(ShapeIdx(index), |clipped| {
                clipped.shape.transform(transform)
            });
        }
    });
    drawn
}

/// Grows or shrinks around a point.
pub fn scaled(around: Pos2, scale: f32) -> TSTransform {
    TSTransform::new(around.to_vec2() * (1.0 - scale), scale)
}

/// Draws a page that fades in and rises when `key` changes.
pub fn page<R>(ui: &mut Ui, id: Id, key: u64, draw: impl FnOnce(&mut Ui) -> R) -> R {
    match changed(ui.ctx(), id, key, 0.26) {
        Some(part) => {
            let part = ease(part);
            moved(ui, part, draw, |_| {
                TSTransform::from_translation(vec2(0.0, 28.0 * (1.0 - part)))
            })
        }
        None => draw(ui),
    }
}

/// Zito hops when he shows up and when the pointer reaches him: where he is
/// and how tall he stands, as a part of his size.
pub fn hop(ui: &Ui, id: Id, rect: Rect) -> (Vec2, f32) {
    let ctx = ui.ctx();
    let hovered = ctx
        .input(|input| input.pointer.hover_pos())
        .is_some_and(|at| rect.contains(at));
    // Leaving him alone is no reason to hop.
    let visits = ctx.data_mut(|data| {
        let (visits, was) = data.get_temp_mut_or_insert_with(id.with("visits"), || (0_u64, false));
        *visits += u64::from(hovered && !*was);
        *was = hovered;
        *visits
    });
    if let Some(part) = appeared(ctx, id.with("in"), 0.5) {
        return (vec2(0.0, 40.0 * (1.0 - ease(part))), spring(part).max(0.0));
    }
    match changed(ctx, id.with("hop"), visits, 0.55) {
        // Two hops, the second lower.
        Some(part) => {
            let height = (part * std::f32::consts::TAU).sin().abs() * (1.0 - part);
            (vec2(0.0, -22.0 * height), 1.0 + 0.06 * height)
        }
        None => (Vec2::ZERO, 1.0),
    }
}

/// A number that changes with what it is made from.
pub fn key(of: impl std::hash::Hash) -> u64 {
    use std::hash::{DefaultHasher, Hasher as _};
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs one frame at `time` with the movement on or off.
    fn frame<R>(ctx: &Context, time: f64, moves: bool, run: impl FnOnce(&mut Ui) -> R) -> R {
        ctx.global_style_mut(|style| {
            style.animation_time = if moves { FULL_TIME } else { 0.0 };
        });
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut run = Some(run);
        let mut result = None;
        let mut output = ctx.run_ui(input, |ui| {
            if let Some(run) = run.take() {
                result = Some(run(ui));
            }
        });
        output.textures_delta.clear();
        result.unwrap()
    }

    #[test]
    fn only_a_message_that_just_came_moves_and_then_rests() {
        let ctx = Context::default();
        let now = crate::util::now();
        let at = |time, timestamp: i64, moves| {
            frame(&ctx, time, moves, |ui| {
                arrival(ui.ctx(), Id::unique(("m", timestamp)), timestamp)
            })
        };
        assert_eq!(at(1.0, now, false), None, "animations are off");
        assert_eq!(at(1.0, now - 60, true), None, "an old message");
        assert_eq!(at(1.0, now, true), Some(0.0));
        assert!(at(1.2, now, true).is_some_and(|part| part > 0.4 && part < 1.0));
        assert_eq!(at(1.5, now, true), None, "it came to rest");
    }

    #[test]
    fn a_change_moves_once_and_a_first_sight_does_not() {
        let ctx = Context::default();
        let at = |time, key, moves| {
            frame(&ctx, time, moves, |ui| {
                changed(ui.ctx(), Id::unique("page"), key, 0.2)
            })
        };
        assert_eq!(at(1.0, 1, true), None);
        assert_eq!(at(2.0, 2, true), Some(0.0));
        assert_eq!(at(2.3, 2, true), None);
        assert_eq!(at(3.0, 3, false), None, "off");
    }

    #[test]
    fn movements_end_exactly_in_place() {
        assert_eq!((ease(1.0), spring(1.0)), (1.0, 1.0));
        let place = scaled(egui::pos2(10.0, 20.0), 0.5) * egui::pos2(10.0, 20.0);
        assert!(place.distance(egui::pos2(10.0, 20.0)) < 0.001);
    }
}
