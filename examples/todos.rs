//! `cargo run --example todos`
//!
//! TodoMVC: persisted state, keyed and cached rows, a derived filter, a
//! confirm dialog, toasts and keyboard shortcuts.

use ripplet::prelude::*;
use serde::{Deserialize, Serialize};

const SERIF: &str = "Instrument Serif";
const MONO: &str = "IBM Plex Mono";

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Todo {
    id: u64,
    title: String,
    done: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}

fn main() {
    App::new("Todos")
        .app_id("dev.ripplet.examples.Todos")
        .size(600., 720.)
        .theme(Theme::light())
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf"))
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        .run(app);
}

fn app() -> Component {
    component(|| {
        // Saved to ~/.local/share/dev.ripplet.examples.Todos/state.json (or the OS equivalent).
        let todos = persisted("todos", Vec::<Todo>::new());
        let filter = signal(Filter::All);
        let draft = signal(String::new());
        let confirm_clear = signal(false);

        let visible = derived(move || {
            let f = filter.get();
            todos.with(|all| {
                all.iter()
                    .filter(|t| match f {
                        Filter::All => true,
                        Filter::Active => !t.done,
                        Filter::Done => t.done,
                    })
                    .cloned()
                    .collect::<Vec<_>>()
            })
        });
        let remaining = derived(move || todos.with(|t| t.iter().filter(|t| !t.done).count()));
        let completed = derived(move || todos.with(|t| t.iter().filter(|t| t.done).count()));

        let rows = for_each(move || visible.get(), |t| t.id, move |todo| todo_row(todo, todos))
            .cached_rows(StyleRefinement::default().w_full().h(px(48.)));

        let add = move |title: String| {
            let title = title.trim().to_string();
            if title.is_empty() {
                return;
            }
            todos.update(|t| {
                let id = t.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                t.push(Todo { id, title, done: false });
            });
            draft.set(String::new());
        };

        shortcut("mod-shift-a", move |_, _| {
            let all_done = untrack(|| remaining.get()) == 0;
            todos.update(|t| t.iter_mut().for_each(|t| t.done = !all_done));
        });
        shortcut("mod-1", move |_, _| filter.set(Filter::All));
        shortcut("mod-2", move |_, _| filter.set(Filter::Active));
        shortcut("mod-3", move |_, _| filter.set(Filter::Done));

        move |_, _| {
            let t = use_theme();
            let left = remaining.get();
            let done = completed.get();
            let current = filter.get();

            let tab = |id: &'static str, label: &'static str, value: Filter| {
                let active = current == value;
                div()
                    .id(id)
                    .cursor_pointer()
                    .pb_0p5()
                    .border_b_1()
                    .border_color(if active { t.text } else { ripplet::gpui::transparent_black() })
                    .text_color(if active { t.text } else { t.muted })
                    .hover(move |s| s.text_color(t.text))
                    .on_click(move |_, _, _| filter.set(value))
                    .child(label)
            };

            ui::page()
                .items_center()
                .child(
                    div()
                        .w_full()
                        .max_w(px(520.))
                        .px_8()
                        .pt_12()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(
                            div()
                                .flex()
                                .items_end()
                                .justify_between()
                                .child(div().font_family(SERIF).text_size(px(52.)).line_height(px(52.)).child("Todo"))
                                .child(
                                    div()
                                        .font_family(MONO)
                                        .text_xs()
                                        .text_color(t.muted)
                                        .pb_2()
                                        .child(format!("{left} OPEN · {done} DONE")),
                                ),
                        )
                        .child(
                            ui::row()
                                .child(
                                    div().flex_1().child(
                                        text_input(draft).placeholder("Add a task, then Enter").autofocus().on_submit(add),
                                    ),
                                )
                                .child(
                                    ui::button("add", "Add", Variant::Primary)
                                        .on_click(move |_, _, _| add(draft.get_untracked())),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_5()
                                .text_sm()
                                .child(tab("all", "All", Filter::All))
                                .child(tab("active", "Open", Filter::Active))
                                .child(tab("done", "Done", Filter::Done))
                                .child(div().flex_1())
                                .when(done > 0, |r| {
                                    r.child(
                                        div()
                                            .id("clear")
                                            .cursor_pointer()
                                            .text_color(t.muted)
                                            .hover(move |s| s.text_color(t.danger))
                                            .on_click(move |_, _, _| confirm_clear.set(true))
                                            .child("Clear done"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .border_t_1()
                                .border_color(t.border)
                                .children(rows.render())
                                .when(rows.is_empty(), |c| {
                                    c.child(
                                        div()
                                            .py_10()
                                            .font_family(SERIF)
                                            .italic()
                                            .text_xl()
                                            .text_color(t.muted)
                                            .child("Nothing here. A clear desk."),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .font_family(MONO)
                                .text_size(px(10.5))
                                .text_color(t.muted)
                                .child("CTRL/⌘ SHIFT A  TOGGLE ALL   ·   CTRL/⌘ 1 2 3  FILTERS"),
                        ),
                )
                .child(modal(confirm_clear, "Clear finished tasks?", move || {
                    ui::column()
                        .gap_4()
                        .child(ui::muted("They're removed for good."))
                        .child(
                            ui::row()
                                .justify_end()
                                .child(
                                    ui::button("cancel", "Keep them", Variant::Ghost)
                                        .on_click(move |_, _, _| confirm_clear.set(false)),
                                )
                                .child(ui::button("confirm", "Clear", Variant::Danger).on_click(move |_, _, _| {
                                    let n = completed.get_untracked();
                                    todos.update(|t| t.retain(|t| !t.done));
                                    confirm_clear.set(false);
                                    toast::success(format!("Cleared {n} task{}", if n == 1 { "" } else { "s" }));
                                })),
                        )
                }))
        }
    })
}

/// One row: set up once per todo id, re-rendered only when this todo changes.
fn todo_row(todo: Memo<Todo>, todos: Signal<Vec<Todo>>) -> Component {
    component(move || {
        let id = todo.get_untracked().id;
        // The checkbox's signal, synced with the list both ways.
        let done = signal(todo.get_untracked().done);
        watch(move || todo.get().done, move |d, _| done.set(*d), false);
        watch(
            move || done.get(),
            move |d, _| {
                todos.update_if(|t| match t.iter_mut().find(|t| t.id == id) {
                    Some(t) if t.done != *d => {
                        t.done = *d;
                        true
                    }
                    _ => false,
                })
            },
            false,
        );
        move |_, _| {
            let t = use_theme();
            let todo = todo.get();
            ui::row()
                .w_full()
                .h(px(48.))
                .border_b_1()
                .border_color(t.border)
                .child(
                    div()
                        .flex_1()
                        .when(todo.done, |d| d.text_color(t.muted).line_through())
                        .child(checkbox(("done", id), done, todo.title.clone())),
                )
                .child(
                    div()
                        .id(("delete", id))
                        .cursor_pointer()
                        .px_2()
                        .text_color(t.muted.opacity(0.6))
                        .hover(move |s| s.text_color(t.danger))
                        .on_click(move |_, _, _| todos.update(|t| t.retain(|t| t.id != id)))
                        .child("✕"),
                )
        }
    })
}
