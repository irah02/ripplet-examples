//! `cargo run --example poster`
//!
//! A poster drawn from a handful of settings. The panel is derived from the
//! struct that holds them (`#[derive(FieldStore, Inspect)]`), the shapes are
//! painted straight to the GPU, and every shuffle can be undone.

use std::f32::consts::TAU;

use ripplet::gpui::{Bounds, PathBuilder, Pixels, Point, Window, canvas, fill, point, size};
use ripplet::prelude::*;

const SERIF: &str = "Instrument Serif";
const MONO: &str = "IBM Plex Mono";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Palette {
    Harbour,
    Orchard,
    Dusk,
    Ink,
}

impl Palette {
    /// Paper first, then the inks.
    fn colours(self) -> [Hsla; 5] {
        let rgb = |hex: u32| Hsla::from(ripplet::gpui::rgb(hex));
        match self {
            Palette::Harbour => [0xf3ead7, 0x173f5f, 0xe4572e, 0xf2a541, 0x3caea3],
            Palette::Orchard => [0xf6f0e0, 0x2f5233, 0xd1495b, 0xedae49, 0x8fb996],
            Palette::Dusk => [0x221d3a, 0xf7c59f, 0xff6b6b, 0x5f4b8b, 0xffe8d6],
            Palette::Ink => [0xf5f3ee, 0x1b1b1b, 0x1b1b1b, 0xd62828, 0x8d8d8d],
        }
        .map(rgb)
    }
}

impl Choices for Palette {
    fn choices() -> Vec<(Self, SharedString)> {
        [Palette::Harbour, Palette::Orchard, Palette::Dusk, Palette::Ink]
            .map(|p| (p, format!("{p:?}").into()))
            .to_vec()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shapes {
    Mixed,
    Arcs,
    Circles,
    Triangles,
}

impl Choices for Shapes {
    fn choices() -> Vec<(Self, SharedString)> {
        [Shapes::Mixed, Shapes::Arcs, Shapes::Circles, Shapes::Triangles]
            .map(|s| (s, format!("{s:?}").into()))
            .to_vec()
    }
}

/// Everything about the poster. Each field gets its own signal, and its own
/// row in the panel.
#[derive(FieldStore, Inspect, Clone, PartialEq, Debug)]
struct Poster {
    #[inspect(section = "Words")]
    title: String,
    #[inspect(section = "Words", label = "Small print")]
    note: String,
    #[inspect(section = "Pattern")]
    shapes: Shapes,
    #[inspect(section = "Pattern")]
    palette: Palette,
    #[inspect(section = "Pattern", min = 2, max = 12, step = 1)]
    columns: u32,
    #[inspect(section = "Pattern", min = 0, max = 1, step = 0.01)]
    fullness: f32,
    #[inspect(section = "Pattern", min = 0, max = 0.4, step = 0.01)]
    spacing: f32,
    #[inspect(section = "Pattern", min = 0, max = 9999, step = 1)]
    seed: u32,
}

impl Default for Poster {
    fn default() -> Self {
        Poster {
            title: "Small Waves".into(),
            note: "An evening of signals and memos".into(),
            shapes: Shapes::Mixed,
            palette: Palette::Harbour,
            columns: 6,
            fullness: 0.9,
            spacing: 0.,
            seed: 7,
        }
    }
}

/// Even, repeatable noise: the same poster always looks the same.
#[derive(Clone)]
struct Dice(u64);

impl Dice {
    fn new(seed: u32, tile: u32) -> Dice {
        Dice((u64::from(seed) << 32) | u64::from(tile))
    }

    /// SplitMix64, as 0..1.
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn pick(&mut self, n: usize) -> usize {
        ((self.roll() * n as f32) as usize).min(n - 1)
    }
}

/// Rows of tiles that fit above the words.
const ROWS_PER_COLUMN: f32 = 1.12;

fn paint_tiles(p: &Poster, area: Bounds<Pixels>, window: &mut Window) {
    let inks = &p.palette.colours()[1..];
    let side = area.size.width / p.columns as f32;
    let rows = (area.size.height / side).round().max(1.) as u32;
    for tile in 0..rows * p.columns {
        let mut dice = Dice::new(p.seed, tile);
        if dice.roll() > p.fullness {
            continue;
        }
        let corner = point(side * (tile % p.columns) as f32, side * (tile / p.columns) as f32);
        let bounds = Bounds::new(area.origin + corner, size(side, side)).inset(side * p.spacing / 2.);
        let (back, front) = (dice.pick(inks.len()), dice.pick(inks.len()));
        // Two inks on most tiles, bare paper behind the others.
        if back != front {
            window.paint_quad(fill(bounds, inks[back].opacity(0.92)));
        }
        paint_shape(p.shapes, &mut dice, bounds, inks[front], window);
    }
}

fn paint_shape(shapes: Shapes, dice: &mut Dice, b: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    let kind = match shapes {
        Shapes::Mixed => dice.pick(4),
        Shapes::Arcs => 0,
        Shapes::Circles => 1 + dice.pick(2),
        Shapes::Triangles => 3,
    };
    let turn = dice.pick(4);
    let side = b.size.width;
    // The corners, starting at one of the four.
    let corners = [b.origin, b.top_right(), b.bottom_right(), b.bottom_left()];
    let corner = |i: usize| corners[(turn + i) % 4];
    let shape = match kind {
        // A quarter of a circle around a corner.
        0 => sector(corner(0), side, (turn as f32) / 4., 0.25),
        1 => sector(b.center(), side / 2., 0., 1.),
        // Half a circle on one side of the tile.
        2 => sector(b.center(), side / 2., turn as f32 / 4., 0.5),
        _ => vec![corner(0), corner(1), corner(2)],
    };
    let mut path = PathBuilder::fill();
    path.add_polygon(&shape, true);
    if let Ok(path) = path.build() {
        window.paint_path(path, ink);
    }
}

/// A slice of a circle, from `start` for `part` of a full turn.
fn sector(centre: Point<Pixels>, radius: Pixels, start: f32, part: f32) -> Vec<Point<Pixels>> {
    let steps = (96. * part) as u32;
    let rim = (0..=steps).map(|i| {
        let (sin, cos) = ((start + part * i as f32 / steps as f32) * TAU).sin_cos();
        centre + point(radius * cos, radius * sin)
    });
    std::iter::once(centre).filter(|_| part < 1.).chain(rim).collect()
}

fn sheet(poster: PosterStore) -> Component {
    component(move || {
        move |_, _| {
            let p = poster.get();
            let [paper, ink, ..] = p.palette.colours();
            let (title, note) = (p.title.clone(), p.note.clone());
            let width = 400.;
            div()
                .debug_selector(|| "sheet".into())
                .w(px(width))
                .flex()
                .flex_col()
                .bg(paper)
                .text_color(ink)
                .shadow_xl()
                .child(
                    canvas(|_, _, _| {}, move |area, _, window, _| paint_tiles(&p, area, window))
                        .w_full()
                        .h(px(width * ROWS_PER_COLUMN)),
                )
                .child(
                    div()
                        .p_6()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(div().font_family(SERIF).text_size(px(52.)).line_height(px(50.)).child(title))
                        .child(div().font_family(MONO).text_size(px(10.5)).child(note.to_uppercase())),
                )
        }
    })
}

/// New settings by chance; the words stay.
fn shuffled(p: &Poster) -> Poster {
    let mut dice = Dice::new(p.seed, u32::MAX);
    let shapes = Shapes::choices();
    let palettes = Palette::choices();
    Poster {
        shapes: shapes[dice.pick(shapes.len())].0,
        palette: palettes[dice.pick(palettes.len())].0,
        columns: 3 + dice.pick(8) as u32,
        fullness: 0.55 + dice.roll() * 0.45,
        spacing: if dice.roll() < 0.6 { 0. } else { dice.roll() * 0.2 },
        seed: dice.pick(10_000) as u32,
        ..p.clone()
    }
}

fn app(poster: PosterStore) -> Component {
    component(move || {
        let history = UndoHistory::new();
        poster.track(&history);
        history.commands();
        command::register(
            Command::new("poster.shuffle", "Shuffle")
                .description("New shapes, colours and layout. The words stay.")
                .keys("mod-r")
                .undoable(history)
                .run(move || poster.set(shuffled(&poster.get_untracked()))),
        );
        command::register(
            Command::new("poster.reset", "Start over")
                .undoable(history)
                .run(move || poster.set(Poster::default())),
        );
        move |_, _| {
            let t = use_theme();
            div()
                .size_full()
                .flex()
                .bg(t.background)
                .text_color(t.text)
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(t.border.opacity(0.6))
                        .child(sheet(poster)),
                )
                .child(
                    div()
                        .w(px(320.))
                        .h_full()
                        .p_6()
                        .flex()
                        .flex_col()
                        .gap_5()
                        .border_l_1()
                        .border_color(t.border)
                        .child(
                            div().font_family(SERIF).text_size(px(34.)).line_height(px(36.)).child("Poster"),
                        )
                        .child(inspector("poster", poster))
                        .child(div().flex_1())
                        .child(
                            ui::row()
                                .child(
                                    ui::button("shuffle", "Shuffle", Variant::Primary)
                                        .on_click(|_, _, _| command::trigger("poster.shuffle", Args::new())),
                                )
                                .child(
                                    ui::button("undo", "Undo", Variant::Ghost)
                                        .when(!history.can_undo(), |b| b.opacity(0.4))
                                        .on_click(|_, _, _| command::trigger("edit.undo", Args::new())),
                                ),
                        ),
                )
                .child(command_palette())
        }
    })
}

fn main() {
    App::new("Poster")
        .app_id("dev.ripplet.examples.Poster")
        .size(980., 700.)
        .theme(Theme::light())
        .automation(true)
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        .run(|| app(field_store(Poster::default())));
}

#[cfg(test)]
mod tests {
    use super::*;
    use ripplet::testing::{click, exists, mount_app, press};

    #[gpui::test]
    fn shuffling_keeps_the_words_and_undoes(cx: &mut gpui::TestAppContext) {
        let poster = field_store(Poster::default());
        let cx = mount_app(cx, move || app(poster));
        assert!(exists(cx, "sheet"));
        poster.title.set("Kept".into());
        let before = poster.get_untracked();
        click(cx, "shuffle");
        let after = poster.get_untracked();
        assert_ne!(after.seed, before.seed);
        assert_eq!(after.title, "Kept");
        press(cx, "secondary-z");
        assert_eq!(poster.get_untracked(), before);
    }

    #[test]
    fn dice_repeat_and_stay_in_range() {
        let rolls = |seed| {
            let mut dice = Dice::new(seed, 3);
            (0..500).map(|_| dice.roll()).collect::<Vec<_>>()
        };
        assert_eq!(rolls(1), rolls(1));
        assert_ne!(rolls(1), rolls(2));
        assert!(rolls(9).iter().all(|r| (0. ..1.).contains(r)));
    }
}
