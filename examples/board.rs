//! `cargo run --example board`
//!
//! A board of cards to drag between columns. Every action is a command, so
//! each has a shortcut, a palette entry (Ctrl+Shift+P) and undo, and agents can
//! use the board over MCP (`cargo run --example board -- --mcp`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ripplet::command::{Value, json};
use ripplet::gpui::{Bounds, Pixels, Point, canvas, point};
use ripplet::prelude::*;
use serde::{Deserialize, Serialize};

const SERIF: &str = "Instrument Serif";
const MONO: &str = "IBM Plex Mono";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Column {
    Next,
    Doing,
    Done,
}

impl Column {
    const ALL: [Column; 3] = [Column::Next, Column::Doing, Column::Done];

    fn title(self) -> &'static str {
        match self {
            Column::Next => "Next",
            Column::Doing => "Doing",
            Column::Done => "Done",
        }
    }

    /// The column `by` places to the right, if there is one.
    fn beside(self, by: isize) -> Option<Column> {
        let i = Column::ALL.iter().position(|c| *c == self)?;
        Column::ALL.get(i.checked_add_signed(by)?).copied()
    }
}

/// Cards of a column are in the order they have in the list of all cards.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
struct Card {
    id: u64,
    title: String,
    column: Column,
}

/// Moves a card in front of the card `before`, or to the end of `column`.
fn place(cards: &mut Vec<Card>, id: u64, column: Column, before: Option<u64>) {
    if before == Some(id) {
        return;
    }
    let Some(from) = cards.iter().position(|c| c.id == id) else { return };
    let card = Card { column, ..cards.remove(from) };
    let to = before.and_then(|b| cards.iter().position(|c| c.id == b)).unwrap_or(cards.len());
    cards.insert(to, card);
}

fn sample() -> Vec<Card> {
    [
        ("Drag me to another column", Column::Next),
        ("Drop between two cards to reorder", Column::Next),
        ("Undo it with Ctrl+Z", Column::Next),
        ("Click a card, then Alt+→", Column::Doing),
        ("Read board.rs", Column::Doing),
        ("Install Rust", Column::Done),
    ]
    .into_iter()
    .zip(1..)
    .map(|((title, column), id)| Card { id, title: title.into(), column })
    .collect()
}

/// A card on its way.
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    id: u64,
    /// The card's top-left corner and width, in the window.
    at: Point<Pixels>,
    width: Pixels,
    /// Where it would land: a column, and the card it goes in front of.
    to: (Column, Option<u64>),
}

/// Where things are in the window, noted whenever they are laid out.
#[derive(Default)]
struct Places {
    columns: HashMap<Column, Bounds<Pixels>>,
    cards: HashMap<u64, Bounds<Pixels>>,
}

/// The app's state: a bundle of signals, `Copy`, handed to every view.
#[derive(Clone, Copy)]
struct Board {
    cards: Signal<Vec<Card>>,
    selected: Signal<Option<u64>>,
    drag: Signal<Option<Drag>>,
    places: Signal<Rc<RefCell<Places>>>,
    history: UndoHistory,
}

impl Board {
    fn new(cards: Signal<Vec<Card>>) -> Board {
        let history = UndoHistory::new();
        Board {
            cards: history.track(cards),
            selected: signal(None),
            drag: signal(None),
            places: signal(Rc::default()),
            history,
        }
    }

    fn card(&self, id: u64) -> Option<Card> {
        self.cards.with(|cards| cards.iter().find(|c| c.id == id).cloned())
    }

    /// Where a card dropped with its centre at `p` lands.
    fn landing(&self, id: u64, p: Point<Pixels>) -> Option<(Column, Option<u64>)> {
        let places = self.places.get_untracked();
        let places = places.borrow();
        let distance =
            |c: &Column| places.columns.get(c).map_or(f32::MAX, |b| f32::from(b.center().x - p.x).abs());
        let column = Column::ALL.into_iter().min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        let before = self.cards.with_untracked(|cards| {
            let mut below = cards.iter().filter(|c| c.column == column && c.id != id);
            below.find(|c| places.cards.get(&c.id).is_some_and(|b| b.center().y > p.y)).map(|c| c.id)
        });
        Some((column, before))
    }

    fn on_drag(&self, id: u64, e: &DragEvent) {
        match e.phase {
            DragPhase::Start => self.selected.set(Some(id)),
            // A click with a shaky hand isn't a drag.
            DragPhase::Move if self.drag.with_untracked(Option::is_some) || e.total().magnitude() > 4. => {
                let at = e.bounds.origin + e.total();
                let size = e.bounds.size;
                let centre = at + point(size.width / 2., size.height / 2.);
                if let Some(to) = self.landing(id, centre) {
                    self.drag.set(Some(Drag { id, at, width: size.width, to }));
                }
            }
            DragPhase::End => {
                if let Some(Drag { to: (column, before), .. }) = self.drag.get_untracked() {
                    batch(|| {
                        self.drag.set(None);
                        self.history
                            .transact("Move card", || self.cards.update(|c| place(c, id, column, before)));
                    });
                }
            }
            _ => {}
        }
    }
}

fn register_commands(board: Board) {
    let Board { cards, selected, history, .. } = board;
    history.commands(); // Ctrl+Z and Ctrl+Shift+Z

    command::register(
        Command::new("card.add", "Add card")
            .description("Adds a card at the end of a column (next, doing or done). Returns its id.")
            .param(Param::string("title", "What to do"))
            .param(Param::string("column", "next unless given").optional())
            .undoable(history)
            .run_with(move |args| {
                let title: String = args.get("title")?;
                let title = title.trim().to_string();
                if title.is_empty() {
                    return Err("a card needs a title".into());
                }
                let column = args.opt("column")?.unwrap_or(Column::Next);
                let id = cards.with_untracked(|c| c.iter().map(|c| c.id).max().unwrap_or(0) + 1);
                cards.update(|c| c.push(Card { id, title, column }));
                Ok(json!({ "id": id }))
            }),
    );
    command::register(
        Command::new("card.move", "Move card")
            .description("Moves a card to the end of a column (next, doing or done).")
            .param(Param::integer("id", "Which card"))
            .param(Param::string("column", "Where to"))
            .undoable(history)
            .run_with(move |args| {
                let (id, column) = (args.get("id")?, args.get("column")?);
                untrack(|| board.card(id)).ok_or(format!("no card {id}"))?;
                cards.update(|c| place(c, id, column, None));
                Ok(Value::Null)
            }),
    );
    command::register(
        Command::new("card.list", "List cards")
            .description("Every card with its id, title and column, in order.")
            .hide_from_palette()
            .run_with(move |_| Ok(json!(cards.get_untracked()))),
    );
    for (id, label, keys, by) in
        [("card.right", "Move card right", "alt-right", 1), ("card.left", "Move card left", "alt-left", -1)]
    {
        // The selected card, and the column it would go to.
        let target = move || {
            let card = board.card(selected.get()?)?;
            Some((card.id, card.column.beside(by)?))
        };
        command::register(
            Command::new(id, label)
                .keys(keys)
                .enabled_when(move || target().is_some())
                .undoable(history)
                .run(move || {
                    if let Some((id, column)) = untrack(target) {
                        cards.update(|c| place(c, id, column, None));
                    }
                }),
        );
    }
    command::register(
        Command::new("card.delete", "Delete card")
            .keys("backspace")
            .also_keys("delete")
            .yield_to_text_input()
            .enabled_when(move || selected.get().is_some_and(|id| board.card(id).is_some()))
            .undoable(history)
            .run(move || {
                if let Some(card) = untrack(|| board.card(selected.get()?)) {
                    cards.update(|c| c.retain(|c| c.id != card.id));
                    toast::info(format!(
                        "Deleted “{}”. {} to undo.",
                        card.title,
                        command::format_keys("mod-z")
                    ));
                }
            }),
    );
}

/// An invisible layer that reports where its parent is.
fn locate(f: impl FnOnce(Bounds<Pixels>) + 'static) -> impl IntoElement {
    canvas(move |bounds, _, _| f(bounds), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

fn card_face(card: &Card) -> Div {
    let t = use_theme();
    div()
        .relative()
        .w_full()
        .px_3()
        .py(px(11.))
        .rounded(px(6.))
        .border_1()
        .border_color(t.border)
        .bg(t.background)
        .text_sm()
        .line_height(px(19.))
        .when(card.column == Column::Done, |d| d.text_color(t.muted))
        .child(card.title.clone())
}

fn card_view(board: Board, card: Memo<Card>) -> Component {
    component(move || {
        let id = card.get_untracked().id;
        // Memos, so that a drag elsewhere on the board leaves this card alone.
        let dragged = derived(move || board.drag.get().is_some_and(|d| d.id == id));
        let selected = derived(move || board.selected.get() == Some(id));
        let landing = derived(move || board.drag.get().is_some_and(|d| d.to.1 == Some(id)));
        move |_, _| {
            let t = use_theme();
            let places = board.places.get();
            div().flex().flex_col().child(gap(landing.get())).child(
                drag_area(format!("card-{id}"), move |e, _, _| board.on_drag(id, e))
                    .cursor_grab()
                    .when(dragged.get(), |d| d.opacity(0.3))
                    .child(
                        card_face(&card.get())
                            .when(selected.get(), |d| d.border_color(t.accent))
                            .hover(move |s| s.bg(t.surface))
                            .child(locate(move |b| _ = places.borrow_mut().cards.insert(id, b))),
                    ),
            )
        }
    })
}

/// The space above a card, with a line when a card would land there.
fn gap(landing: bool) -> Div {
    let t = use_theme();
    div().h(px(9.)).py(px(3.5)).child(div().size_full().rounded_full().when(landing, |d| d.bg(t.accent)))
}

fn column_view(board: Board, column: Column) -> Component {
    component(move || {
        let cards = derived(move || {
            board.cards.with(|c| c.iter().filter(|c| c.column == column).cloned().collect::<Vec<_>>())
        });
        let landing = derived(move || board.drag.get().is_some_and(|d| d.to == (column, None)));
        let over = derived(move || board.drag.get().is_some_and(|d| d.to.0 == column));
        let rows = for_each(move || cards.get(), |c| c.id, move |card| card_view(board, card));
        move |_, _| {
            let t = use_theme();
            let places = board.places.get();
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .px_3()
                .pt_3()
                .pb_6()
                .rounded(px(10.))
                .bg(if over.get() { t.border.opacity(0.55) } else { t.surface })
                .child(locate(move |b| _ = places.borrow_mut().columns.insert(column, b)))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .items_end()
                        .px_1()
                        .child(div().font_family(SERIF).text_size(px(25.)).child(column.title()))
                        .child(
                            div()
                                .font_family(MONO)
                                .text_xs()
                                .pb_1()
                                .text_color(t.muted)
                                .child(cards.with(Vec::len).to_string()),
                        ),
                )
                .children(rows.render())
                .child(gap(landing.get()))
        }
    })
}

/// The dragged card, under the pointer.
fn ghost(board: Board) -> Component {
    component(move || {
        move |_, _| {
            div().absolute().top_0().left_0().children(board.drag.get().and_then(|d| {
                let card = board.card(d.id)?;
                Some(
                    div()
                        .absolute()
                        .left(d.at.x)
                        .top(d.at.y)
                        .w(d.width)
                        .child(card_face(&card).shadow_lg().border_color(use_theme().accent)),
                )
            }))
        }
    })
}

fn app(board: Board) -> Component {
    component(move || {
        register_commands(board);
        let draft = signal(String::new());
        let add = move |title: String| {
            if command::run("card.add", Args::new().with("title", title)).is_ok() {
                draft.set(String::new());
            }
        };
        let hint = ["mod-shift-p", "mod-z"].map(command::format_keys);
        move |_, _| {
            let t = use_theme();
            ui::page()
                .relative()
                .p_8()
                .gap_5()
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap_8()
                        .child(
                            div().font_family(SERIF).text_size(px(44.)).line_height(px(46.)).child("Board"),
                        )
                        .child(
                            div().flex_1().max_w(px(380.)).child(
                                text_input(draft)
                                    .key("new-card")
                                    .placeholder("Add a card, then Enter")
                                    .on_submit(add),
                            ),
                        )
                        .child(div().flex_1())
                        .child(
                            div().font_family(MONO).text_size(px(10.5)).text_color(t.muted).pb_1().child(
                                format!("{}  COMMANDS   ·   {}  UNDO", hint[0], hint[1]).to_uppercase(),
                            ),
                        ),
                )
                .child(div().flex_1().flex().gap_4().children(Column::ALL.map(|c| column_view(board, c))))
                .child(ghost(board))
                .child(command_palette())
        }
    })
}

fn main() {
    App::new("Board")
        .app_id("dev.ripplet.examples.Board")
        .size(980., 640.)
        .theme(Theme::light())
        .automation(true)
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        .run(|| app(Board::new(persisted("cards", sample()))));
}

#[cfg(test)]
mod tests {
    use super::*;
    use ripplet::testing::{click, drag, exists, mount_app, press, trace, type_text};

    fn ids(board: Board, column: Column) -> Vec<u64> {
        board.cards.with_untracked(|c| c.iter().filter(|c| c.column == column).map(|c| c.id).collect())
    }

    #[gpui::test]
    fn cards_drag_between_columns_and_back_with_undo(cx: &mut gpui::TestAppContext) {
        let board = Board::new(signal(sample()));
        let cx = mount_app(cx, move || app(board));
        // One column to the right, level with its first card.
        let trace = trace();
        drag(cx, "card-1", (0.5, 0.5), (1.6, 0.3), 12);
        assert_eq!(ids(board, Column::Next), [2, 3]);
        assert_eq!(ids(board, Column::Doing), [1, 4, 5], "in front of the card it was dropped on");
        assert_eq!(trace.work().commands, 0);
        press(cx, "secondary-z");
        assert_eq!(ids(board, Column::Next), [1, 2, 3], "a drag is one step");
        // Below every card: to the end.
        drag(cx, "card-1", (0.5, 0.5), (0.5, 9.), 12);
        assert_eq!(ids(board, Column::Next), [2, 3, 1]);
        // A shaky click only selects.
        drag(cx, "card-2", (0.5, 0.5), (0.505, 0.5), 2);
        assert_eq!(ids(board, Column::Next), [2, 3, 1]);
        assert_eq!(board.selected.get_untracked(), Some(2));
    }

    #[gpui::test]
    fn the_keyboard_and_agents_can_do_it_all(cx: &mut gpui::TestAppContext) {
        let board = Board::new(signal(sample()));
        let cx = mount_app(cx, move || app(board));
        click(cx, "card-4");
        press(cx, "alt-right alt-right alt-left backspace");
        assert_eq!(ids(board, Column::Doing), [5]);
        assert!(!exists(cx, "card-4"));
        press(cx, "secondary-z");
        assert!(exists(cx, "card-4"));

        let add = |args: Args| command::run("card.add", args);
        let id = add(Args::new().with("title", "Ship it").with("column", "doing")).unwrap()["id"].clone();
        command::run("card.move", Args::new().with("id", id).with("column", "done")).unwrap();
        assert_eq!(ids(board, Column::Done), [6, 7]);
        assert!(add(Args::new().with("title", " ")).is_err());
        assert!(add(Args::new().with("title", "x").with("column", "limbo")).is_err());
        type_text(cx, "");
    }
}
