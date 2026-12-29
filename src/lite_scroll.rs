//! The mouse wheel's smoothing.
//!
//! egui eases a wheel notch out but starts it at full speed, so each notch
//! begins with a jump. Passing its deltas through one more filter makes the
//! page pick up speed and slow down again. The page ends exactly where it
//! would have; fingers on a touchpad already move smoothly and are left alone.

use egui::{Context, Event, MouseWheelUnit, TouchPhase, Vec2};

use crate::lite::Animations;

/// How long the added filter takes to let go of most of a notch, in seconds.
const EASE: f32 = 0.055;
/// What is left of a notch once it is not worth another frame, in points.
const REST: f32 = 0.4;
/// The smallest part of a notch that counts as a wheel's click. Touchpads and
/// free-spinning wheels send smaller ones, already smooth.
const CLICK: f32 = 0.9;

#[derive(Debug, Default)]
pub struct WheelEase {
    /// Scrolling taken from egui and not yet given to the page.
    waiting: Vec2,
    /// Scrolling already given ahead of egui, which still has to hand it out.
    ahead: Vec2,
    /// Whether the scrolling under way comes from a wheel that clicks.
    clicks: bool,
}

impl WheelEase {
    /// Whether a notch is still moving the page.
    pub fn moving(&self) -> bool {
        self.waiting != Vec2::ZERO
    }

    /// Eases this frame's scrolling. Call it once per pass, after
    /// `Scrolling::apply` and before anything scrolls.
    pub fn apply(&mut self, ctx: &Context, animations: Animations) {
        let first_pass = ctx.current_pass_index() == 0;
        let speed = ctx.options(|options| options.input_options.line_scroll_speed);
        let (delta, notch, dt) = ctx.input(|input| {
            let mut notch = None;
            for event in &input.events {
                if let Event::MouseWheel {
                    unit,
                    delta,
                    phase: TouchPhase::Move,
                    modifiers,
                    ..
                } = event
                {
                    let clicks = *unit != MouseWheelUnit::Point && delta.abs().max_elem() >= CLICK;
                    // Turned sideways or zooming: egui knows what it means.
                    let plain = *unit == MouseWheelUnit::Line && modifiers.is_none();
                    let whole = if plain { *delta * speed } else { Vec2::ZERO };
                    let (_, so_far) = notch.unwrap_or((clicks, Vec2::ZERO));
                    notch = Some((clicks, so_far + whole));
                }
            }
            (
                input.smooth_scroll_delta,
                notch,
                input.stable_dt.clamp(0.0, 1.0 / 30.0),
            )
        });
        if let Some((clicks, _)) = notch {
            self.clicks = clicks;
        }
        let given = match animations {
            Animations::Desligadas => {
                // The whole notch at once, then nothing of egui's own easing.
                let mut given = std::mem::take(&mut self.waiting) + delta;
                if let Some((true, whole)) = notch {
                    given += whole;
                    self.ahead += whole;
                }
                for axis in 0..2 {
                    let due = delta[axis];
                    let ahead = self.ahead[axis];
                    if due != 0.0 && due.signum() == ahead.signum() {
                        let taken = due.abs().min(ahead.abs()) * due.signum();
                        given[axis] -= taken;
                        self.ahead[axis] -= taken;
                    }
                }
                given
            }
            Animations::Completas if self.clicks || self.moving() => {
                self.ahead = Vec2::ZERO;
                for axis in 0..2 {
                    // Turning back answers at once.
                    if delta[axis] * self.waiting[axis] < 0.0 {
                        self.waiting[axis] = 0.0;
                    }
                }
                self.waiting += delta;
                if first_pass {
                    let share = 1.0 - (-dt / EASE).exp();
                    let mut given = self.waiting * share;
                    for axis in 0..2 {
                        if delta[axis] == 0.0 && self.waiting[axis].abs() < REST {
                            given[axis] = self.waiting[axis];
                        }
                    }
                    self.waiting -= given;
                    given
                } else {
                    // A pass drawn again already had its share.
                    Vec2::ZERO
                }
            }
            _ => {
                self.ahead = Vec2::ZERO;
                std::mem::take(&mut self.waiting) + delta
            }
        };
        if given != delta {
            ctx.input_mut(|input| input.smooth_scroll_delta = given);
        }
        if self.moving() {
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HZ: f64 = 240.0;

    /// What each frame scrolls after `notches` clicks, one every `every`
    /// frames, until the page rests.
    fn scroll(animations: Animations, notches: &[(usize, f32)], unit: MouseWheelUnit) -> Vec<f32> {
        let ctx = Context::default();
        ctx.options_mut(|options| options.input_options.line_scroll_speed = 100.0);
        let mut ease = WheelEase::default();
        (0..240)
            .map(|frame| {
                let events = notches
                    .iter()
                    .filter(|(at, _)| *at == frame)
                    .map(|(_, delta)| Event::MouseWheel {
                        unit,
                        delta: Vec2::new(0.0, *delta),
                        modifiers: egui::Modifiers::NONE,
                        phase: TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                    })
                    .collect();
                let mut given = 0.0;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        time: Some(frame as f64 / HZ),
                        predicted_dt: 1.0 / HZ as f32,
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        ease.apply(ui.ctx(), animations);
                        given = ui.ctx().input(|input| input.smooth_scroll_delta.y);
                    },
                );
                output.textures_delta.clear();
                given
            })
            .collect()
    }

    #[test]
    fn a_notch_picks_up_speed_and_slows_down_without_changing_its_length() {
        let steps = scroll(Animations::Completas, &[(2, -1.0)], MouseWheelUnit::Line);
        let total: f32 = steps.iter().sum();
        assert!((total + 100.0).abs() < 0.01, "{total}");
        let fastest = steps.iter().copied().fold(0.0, f32::min);
        assert!(
            steps[2] > fastest / 3.0,
            "it starts at {} of at most {fastest}",
            steps[2]
        );
        let peak = steps.iter().position(|step| *step == fastest).unwrap();
        assert!((5..24).contains(&peak), "fastest at frame {peak}");
        // At rest within half a second, asking for no more frames.
        assert!(steps[122..].iter().all(|step| *step == 0.0));
    }

    #[test]
    fn turned_off_a_notch_lands_at_once() {
        let steps = scroll(Animations::Desligadas, &[(2, -1.0)], MouseWheelUnit::Line);
        assert!((steps[2] + 100.0).abs() < 0.01, "{}", steps[2]);
        assert!(steps[3..].iter().all(|step| step.abs() < 0.01));
    }

    #[test]
    fn turning_back_answers_at_once() {
        let steps = scroll(
            Animations::Completas,
            &[(2, -1.0), (30, 1.0)],
            MouseWheelUnit::Line,
        );
        assert!(steps[29] < 0.0);
        assert!(steps[36] > 0.0, "{}", steps[36]);
    }

    #[test]
    fn a_touchpad_is_left_alone() {
        let moves: Vec<_> = (2..20).map(|frame| (frame, -3.0)).collect();
        let eased = scroll(Animations::Completas, &moves, MouseWheelUnit::Point);
        let plain = scroll(Animations::Leves, &moves, MouseWheelUnit::Point);
        assert_eq!(eased, plain);
    }
}
