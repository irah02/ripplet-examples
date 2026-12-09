//! `cargo run --example big_list --release`
//!
//! 100,000 searchable rows: `virtual_list` builds only the visible ones, and a
//! `derived` filter recomputes as you type.

use ripplet::prelude::*;

const MONO: &str = "IBM Plex Mono";
const NAMES: [&str; 12] =
    ["Ada", "Alan", "Barbara", "Claude", "Dennis", "Edsger", "Frances", "Grace", "Ken", "Linus", "Margaret", "Niklaus"];
const CITIES: [&str; 8] = ["Berlin", "Chennai", "Lagos", "Lima", "Oslo", "Seoul", "Toronto", "Zurich"];

#[derive(Clone, PartialEq)]
struct Person {
    id: usize,
    name: String,
    city: &'static str,
    score: u32,
}

fn main() {
    App::new("People")
        .app_id("dev.ripplet.examples.BigList")
        .size(760., 780.)
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        .run(|| {
            component(|| {
                let people: Vec<Person> = (0..100_000)
                    .map(|i| Person {
                        id: i,
                        name: format!("{} {}", NAMES[i * 7 % NAMES.len()], i),
                        city: CITIES[i * 13 % CITIES.len()],
                        score: (i as u32).wrapping_mul(2_654_435_761) % 1000,
                    })
                    .collect();
                let query = signal(String::new());
                let matches = derived(move || {
                    let q = query.get().to_lowercase();
                    people
                        .iter()
                        .filter(|p| {
                            q.is_empty() || p.name.to_lowercase().contains(&q) || p.city.to_lowercase().contains(&q)
                        })
                        .cloned()
                        .collect::<Vec<_>>()
                });
                move |_, _| {
                    let t = use_theme();
                    let count = matches.with(Vec::len);
                    let column = |label: &'static str| {
                        div().font_family(MONO).text_size(px(10.5)).text_color(t.muted).child(label)
                    };
                    ui::page()
                        .p_8()
                        .gap_4()
                        .child(
                            ui::row()
                                .items_end()
                                .justify_between()
                                .child(div().text_2xl().font_weight(ripplet::gpui::FontWeight::SEMIBOLD).child("People"))
                                .child(
                                    div()
                                        .font_family(MONO)
                                        .text_sm()
                                        .text_color(t.muted)
                                        .child(format!("{count:>6} / 100000")),
                                ),
                        )
                        .child(text_input(query).placeholder("Filter by name or city").autofocus())
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .child(
                                    ui::row()
                                        .h(px(30.))
                                        .px_2()
                                        .border_b_1()
                                        .border_color(t.border)
                                        .child(column("ID").w(px(80.)))
                                        .child(column("NAME").flex_1())
                                        .child(column("CITY").w(px(110.)))
                                        .child(column("SCORE").w(px(60.)).text_right()),
                                )
                                .child(
                                    virtual_list("people", matches, move |_, p: &Person| {
                                        ui::row()
                                            .h(px(34.))
                                            .px_2()
                                            .border_b_1()
                                            .border_color(t.border.opacity(0.55))
                                            .hover(move |s| s.bg(t.surface))
                                            .child(
                                                div()
                                                    .w(px(80.))
                                                    .font_family(MONO)
                                                    .text_sm()
                                                    .text_color(t.muted)
                                                    .child(p.id.to_string()),
                                            )
                                            .child(div().flex_1().child(p.name.clone()))
                                            .child(div().w(px(110.)).text_color(t.muted).child(p.city))
                                            .child(
                                                div()
                                                    .w(px(60.))
                                                    .text_right()
                                                    .font_family(MONO)
                                                    .text_sm()
                                                    .child(p.score.to_string()),
                                            )
                                    })
                                    .flex_1(),
                                ),
                        )
                }
            })
        });
}
