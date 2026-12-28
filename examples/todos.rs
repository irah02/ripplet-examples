//! `cargo run --example todos`
//!
//! TodoMVC: persisted state, keyed and cached rows and a derived filter. The
//! actions are commands, so each has a shortcut, undo and a palette entry
//! (Ctrl+Shift+P), and agents can call them (`-- --mcp`).

use ripplet::prelude::*;
use serde::{Deserialize, Serialize};

const SERIF: &str = "Instrument Serif";
const MONO: &str = "IBM Plex Mono";

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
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
        .automation(true)
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf"))
        .font(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"))
        // Saved to ~/.local/share/dev.ripplet.examples.Todos/state.json (or the OS equivalent).
        .run(|| app(persisted("todos", Vec::new())));
}

/// Everything the app does. Each is one undo step.
fn register_commands(todos: Signal<Vec<Todo>>, history: UndoHistory) {
    let any = move |done: bool| todos.with(|t| t.iter().any(|t| t.done == done));
    history.commands(); // Ctrl+Z and Ctrl+Shift+Z
    command::register(
        Command::new("todo.add", "Add task")
            .description("Adds a task and returns its id.")
            .param(Param::string("title", "What to do"))
            .undoable(history)
            .run_with(move |args| {
                let title: String = args.get("title")?;
                let title = title.trim().to_string();
                if title.is_empty() {
                    return Err("a task needs a title".into());
                }
                let id = todos.with_untracked(|t| t.iter().map(|t| t.id).max().unwrap_or(0) + 1);
                todos.update(|t| t.push(Todo { id, title, done: false }));
                Ok(command::json!({ "id": id }))
            }),
    );
    command::register(
        Command::new("todo.toggle-all", "Finish or reopen all tasks")
            .keys("mod-shift-a")
            .enabled_when(move || any(true) || any(false))
            .undoable(history)
            .run(move || {
                let done = untrack(|| any(false));
                todos.update(|t| t.iter_mut().for_each(|t| t.done = done));
            }),
    );
    command::register(
        Command::new("todo.clear-done", "Clear finished tasks")
            .keys("mod-shift-backspace")
            .enabled_when(move || any(true))
            .undoable(history)
            .run(move || {
                let before = todos.with_untracked(Vec::len);
                todos.update(|t| t.retain(|t| !t.done));
                let n = before - todos.with_untracked(Vec::len);
                toast::success(format!("Cleared {n} task{}", if n == 1 { "" } else { "s" }));
            }),
    );
}

fn app(todos: Signal<Vec<Todo>>) -> Component {
    component(move || {
        let history = UndoHistory::new();
        history.track(todos);
        register_commands(todos, history);
        let filter = signal(Filter::All);
        let draft = signal(String::new());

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

        let rows = for_each(move || visible.get(), |t| t.id, move |todo| todo_row(todo, todos, history))
            .cached_rows(StyleRefinement::default().w_full().h(px(48.)));

        let add = move |title: String| {
            if command::run("todo.add", Args::new().with("title", title)).is_ok() {
                draft.set(String::new());
            }
        };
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
                                .child(
                                    div()
                                        .font_family(SERIF)
                                        .text_size(px(52.))
                                        .line_height(px(52.))
                                        .child("Todo"),
                                )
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
                                        text_input(draft)
                                            .placeholder("Add a task, then Enter")
                                            .autofocus()
                                            .on_submit(add),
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
                                .when(history.can_undo(), |r| {
                                    r.child(
                                        div()
                                            .id("undo")
                                            .debug_selector(|| "undo".into())
                                            .cursor_pointer()
                                            .text_color(t.muted)
                                            .hover(move |s| s.text_color(t.text))
                                            .on_click(|_, _, _| command::trigger("edit.undo", Args::new()))
                                            .child("Undo"),
                                    )
                                })
                                .when(done > 0, |r| {
                                    r.child(
                                        div()
                                            .id("clear")
                                            .debug_selector(|| "clear".into())
                                            .cursor_pointer()
                                            .text_color(t.muted)
                                            .hover(move |s| s.text_color(t.danger))
                                            .on_click(|_, _, _| {
                                                command::trigger("todo.clear-done", Args::new())
                                            })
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
                                .child("CTRL/⌘ SHIFT P  COMMANDS   ·   CTRL/⌘ 1 2 3  FILTERS"),
                        ),
                )
                .child(command_palette())
        }
    })
}

/// One row: set up once per todo id, re-rendered only when this todo changes.
fn todo_row(todo: Memo<Todo>, todos: Signal<Vec<Todo>>, history: UndoHistory) -> Component {
    component(move || {
        let id = todo.get_untracked().id;
        // The checkbox's signal, synced with the list both ways.
        let done = signal(todo.get_untracked().done);
        watch(move || todo.get().done, move |d, _| done.set(*d), false);
        watch(
            move || done.get(),
            move |d, _| {
                history.transact(if *d { "Finish task" } else { "Reopen task" }, || {
                    todos.update_if(|t| match t.iter_mut().find(|t| t.id == id) {
                        Some(t) if t.done != *d => {
                            t.done = *d;
                            true
                        }
                        _ => false,
                    })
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
                    div().flex_1().when(todo.done, |d| d.text_color(t.muted).line_through()).child(checkbox(
                        ("done", id),
                        done,
                        todo.title.clone(),
                    )),
                )
                .child(
                    div()
                        .id(("delete", id))
                        .cursor_pointer()
                        .px_2()
                        .text_color(t.muted.opacity(0.6))
                        .hover(move |s| s.text_color(t.danger))
                        .on_click(move |_, _, _| {
                            history.transact("Delete task", || todos.update(|t| t.retain(|t| t.id != id)))
                        })
                        .child("✕"),
                )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ripplet::testing::{click, exists, mount_app, press, settle, trace, type_text};

    fn state(todos: Signal<Vec<Todo>>) -> Vec<(String, bool)> {
        todos.with_untracked(|t| t.iter().map(|t| (t.title.clone(), t.done)).collect())
    }

    #[gpui::test]
    fn add_finish_clear_and_undo(cx: &mut gpui::TestAppContext) {
        let todos = signal(Vec::new());
        let cx = mount_app(cx, move || app(todos));
        // The field has focus from the start, and empties after each task.
        for title in ["Milk", "Bread"] {
            type_text(cx, title);
            press(cx, "enter");
        }
        press(cx, "enter");
        assert_eq!(state(todos), [("Milk".into(), false), ("Bread".into(), false)]);

        todos.update(|t| t[0].done = true);
        settle(cx);
        click(cx, "clear");
        assert_eq!(state(todos), [("Bread".into(), false)]);
        assert!(!exists(cx, "clear"), "nothing left to clear");
        click(cx, "undo");
        assert_eq!(state(todos), [("Milk".into(), true), ("Bread".into(), false)]);
    }

    /// Finishing one task must not redraw the others.
    #[gpui::test]
    fn a_change_redraws_only_its_row(cx: &mut gpui::TestAppContext) {
        let todos =
            signal((1..=20).map(|id| Todo { id, title: format!("Task {id}"), done: false }).collect());
        let trace = trace();
        let cx = mount_app(cx, move || app(todos));
        let before = trace.work();
        todos.update(|t: &mut Vec<Todo>| t[4].done = true);
        settle(cx);
        let work = trace.work() - before;
        assert!(work.needed_renders() <= 4, "the row, its checkbox and the counts, not 20 rows: {work:?}");
    }
}
