//! `cargo run --example showcase`
//!
//! A small multi-page app: a layout with navigation, URL params, async data,
//! shared state via context (the stars are remembered), and keyed lists.

use std::time::Duration;

use ripplet::gpui::Div;
use ripplet::prelude::*;

// ---------------------------------------------------------------------------
// App-wide state, shared through context (like a React context / Solid store)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Session {
    favourites: Signal<Vec<u32>>,
}

impl Session {
    fn toggle(&self, id: u32) {
        self.favourites.update(|f| match f.iter().position(|x| *x == id) {
            Some(i) => {
                f.remove(i);
            }
            None => f.push(id),
        });
    }
    fn is_favourite(&self, id: u32) -> bool {
        self.favourites.with(|f| f.contains(&id))
    }
}

// ---------------------------------------------------------------------------
// A fake async API
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq)]
struct Planet {
    id: u32,
    name: &'static str,
    moons: u32,
    blurb: &'static str,
}

const PLANETS: &[Planet] = &[
    Planet { id: 1, name: "Mercury", moons: 0, blurb: "Smallest planet, closest to the Sun." },
    Planet { id: 2, name: "Venus", moons: 0, blurb: "Hottest planet, thick CO₂ atmosphere." },
    Planet { id: 3, name: "Earth", moons: 1, blurb: "Home. Liquid water, plate tectonics." },
    Planet { id: 4, name: "Mars", moons: 2, blurb: "Red, dusty, with the tallest volcano." },
    Planet { id: 5, name: "Jupiter", moons: 97, blurb: "Gas giant with the Great Red Spot." },
    Planet { id: 6, name: "Saturn", moons: 274, blurb: "Rings of ice, and more moons than any other." },
    Planet { id: 7, name: "Uranus", moons: 29, blurb: "Tipped over: it rolls around the Sun." },
    Planet { id: 8, name: "Neptune", moons: 16, blurb: "Dark, cold, with the fastest winds." },
];

async fn fetch_planet(id: u32) -> Result<Planet, String> {
    sleep(Duration::from_millis(400)).await; // pretend network latency
    PLANETS.iter().find(|p| p.id == id).cloned().ok_or_else(|| format!("No planet #{id}"))
}

// ---------------------------------------------------------------------------
// Layout (Next's app/layout.rs)
// ---------------------------------------------------------------------------

const SERIF: &str = "Instrument Serif";
const MONO: &str = "IBM Plex Mono";

fn nav_link(href: &'static str, label: &'static str) -> impl IntoElement {
    let nav = use_navigator();
    let t = use_theme();
    // "/" is a prefix of everything, so match it exactly.
    let active = if href == "/" { nav.path() == "/" } else { nav.is_active(href) };
    link(href)
        .pb_0p5()
        .text_sm()
        .border_b_1()
        .border_color(if active { t.text } else { ripplet::gpui::transparent_black() })
        .text_color(if active { t.text } else { t.muted })
        .hover(move |s| s.text_color(t.text))
        .child(label)
}

fn shell(outlet: AnyElement) -> impl IntoElement {
    let session = expect_context::<Session>();
    let nav = use_navigator();
    let t = use_theme();
    ui::page()
        .child(
            div()
                .flex()
                .items_center()
                .gap_6()
                .px_10()
                .h(px(64.))
                .border_b_1()
                .border_color(t.border)
                .child(div().font_family(SERIF).text_size(px(26.)).mr_4().child("Planetary"))
                .child(nav_link("/", "Index"))
                .child(nav_link("/planets", "Planets"))
                .child(nav_link("/favourites", "Starred"))
                .child(div().flex_1())
                .child(
                    div()
                        .font_family(MONO)
                        .text_xs()
                        .text_color(t.muted)
                        .child(format!("★ {}", session.favourites.with(Vec::len))),
                )
                .child(
                    ui::button("back", "Back", Variant::Ghost)
                        .when(!nav.can_go_back(), |b| b.opacity(0.35))
                        .on_click(move |_, _, _| nav.go_back()),
                ),
        )
        .child(div().flex_1().px_10().py_8().child(outlet))
}

fn kicker(text: impl Into<SharedString>) -> Div {
    div().font_family(MONO).text_size(px(10.5)).text_color(use_theme().muted).child(text.into())
}

fn title(text: impl Into<SharedString>) -> Div {
    div().font_family(SERIF).text_size(px(48.)).line_height(px(52.)).child(text.into())
}

// ---------------------------------------------------------------------------
// Pages
// ---------------------------------------------------------------------------

fn home_page() -> Component {
    component(|| {
        let seconds = signal(0u32);
        // A ticking clock; the task is cancelled when the page unmounts.
        let task = spawn_local(async move {
            loop {
                sleep(Duration::from_secs(1)).await;
                seconds.update(|s| *s += 1);
            }
        });
        on_cleanup(move || drop(task));

        move |_, _| {
            let t = use_theme();
            div()
                .max_w(px(560.))
                .flex()
                .flex_col()
                .gap_4()
                .child(kicker(format!("ON THIS PAGE FOR {}S", seconds.get())))
                .child(title("A small catalogue of nearby worlds"))
                .child(div().text_color(t.muted).line_height(px(23.)).child(
                    "Routing with layouts, URL parameters, async data, shared state through \
                     context, and a clock that stops when you leave. Built with Ripplet on GPUI.",
                ))
                .child(ui::row().pt_2().child(link("/planets/3?from=index").child(ui::button(
                    "earth",
                    "Read about Earth",
                    Variant::Primary,
                ))))
        }
    })
}

fn planets_page() -> Component {
    component(|| {
        let session = expect_context::<Session>();
        move |_, _| {
            let t = use_theme();
            div().max_w(px(640.)).flex().flex_col().gap_6().child(title("Planets")).child(
                div().flex().flex_col().border_t_1().border_color(t.border).children(PLANETS.iter().map(
                    |p| {
                        let id = p.id;
                        let starred = session.is_favourite(id);
                        ui::row()
                            .h(px(52.))
                            .border_b_1()
                            .border_color(t.border)
                            .child(kicker(format!("{id:02}")).w(px(36.)))
                            .child(
                                link(format!("/planets/{id}"))
                                    .flex_1()
                                    .text_lg()
                                    .hover(move |s| s.text_color(t.muted))
                                    .child(p.name),
                            )
                            .child(
                                kicker(format!("{} MOON{}", p.moons, if p.moons == 1 { "" } else { "S" }))
                                    .w(px(80.)),
                            )
                            .child(
                                div()
                                    .id(("fav", id as usize))
                                    .cursor_pointer()
                                    .px_2()
                                    .text_color(if starred { t.text } else { t.muted.opacity(0.6) })
                                    .on_click(move |_, _, _| session.toggle(id))
                                    .child(if starred { "★" } else { "☆" }),
                            )
                    },
                )),
            )
        }
    })
}

fn planet_page(id: u32, from: Option<String>) -> Component {
    component(move || {
        let session = expect_context::<Session>();
        let planet = resource(move || id, fetch_planet);
        move |_, _| {
            let t = use_theme();
            let body = planet.view(
                || kicker("LOADING…"),
                |p| {
                    let starred = session.is_favourite(id);
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(kicker(format!(
                            "PLANET {:02} · {} MOON{}",
                            p.id,
                            p.moons,
                            if p.moons == 1 { "" } else { "S" }
                        )))
                        .child(title(p.name))
                        .child(
                            div().font_family(SERIF).italic().text_2xl().text_color(t.muted).child(p.blurb),
                        )
                        .child(
                            ui::row()
                                .pt_2()
                                .child(
                                    ui::button(
                                        "fav",
                                        if starred { "Starred" } else { "Star" },
                                        Variant::Primary,
                                    )
                                    .on_click(move |_, _, _| session.toggle(id)),
                                )
                                .child(
                                    ui::button(
                                        "reload",
                                        if planet.refreshing() { "Reloading…" } else { "Reload" },
                                        Variant::Ghost,
                                    )
                                    .on_click(move |_, _, _| planet.refetch()),
                                ),
                        )
                },
            );
            div()
                .max_w(px(560.))
                .flex()
                .flex_col()
                .gap_3()
                .child(body)
                // The neighbours.
                .child(ui::row().pt_6().gap_6().text_sm().text_color(t.muted).children(
                    [(id.wrapping_sub(1), "←"), (id + 1, "→")].into_iter().filter_map(|(id, arrow)| {
                        let name = PLANETS.iter().find(|p| p.id == id)?.name;
                        let text = if arrow == "←" { format!("← {name}") } else { format!("{name} →") };
                        Some(link(format!("/planets/{id}")).hover(move |s| s.text_color(t.text)).child(text))
                    }),
                ))
                .children(from.clone().map(|f| kicker(format!("ARRIVED FROM {}", f.to_uppercase())).pt_6()))
        }
    })
}

fn favourites_page() -> Component {
    component(|| {
        let session = expect_context::<Session>();
        let names = derived(move || {
            session.favourites.with(|ids| {
                ids.iter()
                    .filter_map(|id| PLANETS.iter().find(|p| p.id == *id))
                    .map(|p| (p.id, p.name))
                    .collect::<Vec<_>>()
            })
        });
        move |_, _| {
            let t = use_theme();
            let names = names.get();
            div()
                .max_w(px(640.))
                .flex()
                .flex_col()
                .gap_6()
                .child(title("Starred"))
                .when(names.is_empty(), |c| {
                    c.child(
                        div()
                            .font_family(SERIF)
                            .italic()
                            .text_xl()
                            .text_color(t.muted)
                            .child("Nothing starred yet."),
                    )
                })
                .children(names.into_iter().map(|(id, name)| {
                    link(format!("/planets/{id}"))
                        .text_lg()
                        .py_2()
                        .border_b_1()
                        .border_color(t.border)
                        .child(name)
                }))
        }
    })
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    App::new("Planetary")
        .app_id("dev.ripplet.examples.Showcase")
        .size(900., 620.)
        .theme(Theme::light())
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf"))
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        .run(|| {
            // The root closure runs in an app-lifetime scope: provide shared state here.
            provide_context(Session { favourites: persisted("favourites", vec![3]) });
            app()
        });
}

fn app() -> Component {
    Router::new()
        .route("/", |_| home_page())
        .route("/planets", |_| planets_page())
        .route("/planets/:id", |p| {
            planet_page(p.get("id").and_then(|id| id.parse().ok()).unwrap_or(0), p.query("from"))
        })
        .route("/favourites", |_| favourites_page())
        .fallback(|p| title(format!("Nothing at {}", p.path())))
        .layout(|outlet, _, _| shell(outlet))
        .into_component()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ripplet::testing::{click, mount_app, settle};

    #[gpui::test]
    fn pages_load_star_and_go_back(cx: &mut gpui::TestAppContext) {
        let session = Session { favourites: signal(vec![]) };
        let cx = mount_app(cx, move || {
            component(move || {
                provide_context(session);
                move |_, _| app()
            })
        });
        click(cx, "earth");
        // Earth takes a moment to arrive.
        cx.executor().advance_clock(Duration::from_millis(500));
        settle(cx);
        click(cx, "fav");
        assert_eq!(session.favourites.get_untracked(), [3]);
        click(cx, "back");
        click(cx, "earth");
    }
}
