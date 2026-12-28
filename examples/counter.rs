//! `cargo run --example counter`
//!
//! Signals, derived values, effects, and one component used twice: once with
//! a fixed step, once following a signal owned by the parent.

use ripplet::prelude::*;

const SERIF: &str = "Instrument Serif";
const MONO: &str = "IBM Plex Mono";

/// `step` is a `Prop`: a plain value or a parent's signal. Reading it in render
/// keeps it live either way.
fn counter(label: &'static str, step: impl Into<Prop<i32>>) -> Component {
    let step = step.into();
    component(move || {
        let count = signal(0);
        let doubled = derived(move || count.get() * 2);
        // Effects re-run on change and stop automatically on unmount.
        effect(move || println!("{label}: {}", count.get()));

        move |_, _| {
            let t = use_theme();
            let step = step.get();
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_2()
                .pt_4()
                .border_t_1()
                .border_color(t.border)
                .child(div().font_family(MONO).text_xs().text_color(t.muted).child(label.to_uppercase()))
                .child(
                    div()
                        .font_family(MONO)
                        .text_size(px(72.))
                        .line_height(px(80.))
                        .child(count.get().to_string()),
                )
                .child(
                    div()
                        .font_family(MONO)
                        .text_sm()
                        .text_color(t.muted)
                        .child(format!("× 2 = {}", doubled.get())),
                )
                .child(
                    ui::row()
                        .pt_2()
                        .child(
                            ui::button("dec", format!("− {step}"), Variant::Ghost)
                                .on_click(move |_, _, _| count.update(|n| *n -= step)),
                        )
                        .child(
                            ui::button("inc", format!("+ {step}"), Variant::Primary)
                                .on_click(move |_, _, _| count.update(|n| *n += step)),
                        ),
                )
        }
    })
}

fn main() {
    App::new("Counter")
        .app_id("dev.ripplet.examples.Counter")
        .size(640., 460.)
        .theme(Theme::light())
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        .run(app);
}

fn app() -> Component {
    component(|| {
        let step = signal(1);
        move |_, _| {
            let t = use_theme();
            ui::page()
                .p_10()
                .gap_8()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_family(SERIF).text_size(px(44.)).child("Counters"))
                        .child(
                            div()
                                .text_sm()
                                .text_color(t.muted)
                                .child("One component, two instances. The second follows the shared step."),
                        ),
                )
                // Same component twice: independent state, identified by position.
                .child(
                    div().flex().gap_10().child(counter("Fixed step", 1)).child(counter("Shared step", step)),
                )
                .child(
                    ui::row()
                        .gap_3()
                        .child(div().text_sm().text_color(t.muted).child("Shared step"))
                        .child(segmented("step", step, [(1, "1"), (2, "2"), (5, "5"), (10, "10")])),
                )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ripplet::testing::{click, mount_app, trace};

    /// `RIPPLET_TRACE=1 cargo test --example counter -- --nocapture` prints
    /// everything the click does.
    #[gpui::test]
    fn a_click_does_no_more_than_it_must(cx: &mut gpui::TestAppContext) {
        let trace = trace();
        let cx = mount_app(cx, || counter("Test", 2));
        let before = trace.work();
        click(cx, "inc");
        let work = trace.work() - before;
        // One signal, the doubled value, the printing effect, one redraw.
        assert_eq!((work.writes, work.memos, work.effects, work.needed_renders()), (1, 1, 1, 1));
    }
}
