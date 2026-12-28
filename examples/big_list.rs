//! `cargo run --example big_list --release`
//!
//! 100,000 people to search and sort: `virtual_list` builds only the visible
//! rows, and a `derived` list of positions follows the query and the order.

use std::rc::Rc;
use std::time::{Duration, Instant};

use ripplet::gpui::FontWeight;
use ripplet::prelude::*;

const MONO: &str = "IBM Plex Mono";
const COUNT: usize = 100_000;
const NAMES: [&str; 12] = [
    "Ada", "Alan", "Barbara", "Claude", "Dennis", "Edsger", "Frances", "Grace", "Ken", "Linus", "Margaret",
    "Niklaus",
];
const CITIES: [&str; 8] = ["Berlin", "Chennai", "Lagos", "Lima", "Oslo", "Seoul", "Toronto", "Zurich"];

struct Person {
    id: usize,
    name: String,
    city: &'static str,
    score: u32,
    /// What the filter looks through, in lower case.
    search: String,
}

fn people() -> Vec<Person> {
    (0..COUNT)
        .map(|i| {
            let (name, city) = (format!("{} {i}", NAMES[i * 7 % NAMES.len()]), CITIES[i * 13 % CITIES.len()]);
            let search = format!("{name} {city}").to_lowercase();
            Person { id: i, name, city, score: (i as u32).wrapping_mul(2_654_435_761) % 1000, search }
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
    Id,
    Name,
    City,
    Score,
}

/// Positions of the people that match every word of `query`, in order.
fn find(people: &[Person], query: &str, key: Key, descending: bool) -> Vec<u32> {
    let query = query.to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    let mut found: Vec<u32> = (0..people.len() as u32)
        .filter(|i| words.iter().all(|w| people[*i as usize].search.contains(w)))
        .collect();
    let person = |i: &u32| &people[*i as usize];
    // Stable, so equal rows stay in the order of their ids.
    match key {
        Key::Id => {}
        Key::Name => found.sort_by(|a, b| person(a).name.cmp(&person(b).name)),
        Key::City => found.sort_by_key(|i| person(i).city),
        Key::Score => found.sort_by_key(|i| person(i).score),
    }
    if descending {
        found.reverse();
    }
    found
}

fn app() -> Component {
    component(|| {
        let people = Rc::new(people());
        let query = signal(String::new());
        let order = signal((Key::Id, false));
        let found = derived({
            let people = people.clone();
            move || {
                let start = Instant::now();
                let (key, descending) = order.get();
                let rows = query.with(|q| find(&people, q, key, descending));
                (rows, start.elapsed())
            }
        });
        let rows = derived(move || found.with(|(rows, _)| rows.clone()));

        move |_, _| {
            let t = use_theme();
            let took = found.with(|(_, took): &(_, Duration)| took.as_secs_f64() * 1000.);
            let count = rows.with(Vec::len);
            let (sorted, descending) = order.get();
            let heading = |id: &'static str, label: &'static str, key: Key| {
                let arrow = match (sorted == key, descending) {
                    (false, _) => "",
                    (true, false) => " ↑",
                    (true, true) => " ↓",
                };
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .cursor_pointer()
                    .font_family(MONO)
                    .text_size(px(10.5))
                    .text_color(if sorted == key { t.text } else { t.muted })
                    .hover(move |s| s.text_color(t.text))
                    // Again on the same column turns the order around.
                    .on_click(move |_, _, _| {
                        order.update(|(k, down)| {
                            *down = *k == key && !*down;
                            *k = key;
                        })
                    })
                    .child(format!("{label}{arrow}"))
            };
            let people = people.clone();
            ui::page()
                .p_8()
                .gap_4()
                .child(
                    ui::row()
                        .items_end()
                        .justify_between()
                        .child(div().text_2xl().font_weight(FontWeight::SEMIBOLD).child("People"))
                        .child(
                            div()
                                .font_family(MONO)
                                .text_sm()
                                .text_color(t.muted)
                                .child(format!("{count} of {COUNT} in {took:.1} ms")),
                        ),
                )
                .child(text_input(query).placeholder("Filter by name or city, e.g. “ada oslo”").autofocus())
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
                                .child(heading("by-id", "ID", Key::Id).w(px(80.)))
                                .child(heading("by-name", "NAME", Key::Name).flex_1())
                                .child(heading("by-city", "CITY", Key::City).w(px(110.)))
                                .child(heading("by-score", "SCORE", Key::Score).w(px(70.)).text_right()),
                        )
                        .when(count == 0, |d| {
                            d.child(
                                div()
                                    .p_6()
                                    .text_color(t.muted)
                                    .child("Nobody by that name, or in that city."),
                            )
                        })
                        .child(
                            virtual_list("people", rows, move |_, i: &u32| row(&people[*i as usize]))
                                .flex_1(),
                        ),
                )
        }
    })
}

fn row(p: &Person) -> impl IntoElement + use<> {
    let t = use_theme();
    let figure = |text: String| div().font_family(MONO).text_sm().child(text);
    ui::row()
        .h(px(34.))
        .px_2()
        .border_b_1()
        .border_color(t.border.opacity(0.55))
        .hover(move |s| s.bg(t.surface))
        .child(figure(p.id.to_string()).w(px(80.)).text_color(t.muted))
        .child(div().flex_1().child(p.name.clone()))
        .child(div().w(px(110.)).text_color(t.muted).child(p.city))
        .child(figure(p.score.to_string()).w(px(70.)).text_right())
}

fn main() {
    App::new("People")
        .app_id("dev.ripplet.examples.BigList")
        .size(760., 780.)
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        .run(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ripplet::testing::{click, mount_app, type_text};

    #[test]
    fn finds_every_word_and_sorts() {
        let people = people();
        let oslo = find(&people, "ADA oslo", Key::Score, true);
        assert!(!oslo.is_empty());
        let score = |i: &u32| people[*i as usize].score;
        assert!(oslo.is_sorted_by(|a, b| score(a) >= score(b)));
        assert!(oslo.iter().all(|i| people[*i as usize].search.starts_with("ada ")));
        assert_eq!(find(&people, "", Key::Id, false).len(), COUNT);
        assert!(find(&people, "nobody", Key::Name, false).is_empty());
    }

    #[gpui::test]
    fn typing_and_sorting_draw(cx: &mut gpui::TestAppContext) {
        let cx = mount_app(cx, app);
        type_text(cx, "grace lima");
        for heading in ["by-score", "by-score", "by-name", "by-city", "by-id"] {
            click(cx, heading);
        }
    }
}
