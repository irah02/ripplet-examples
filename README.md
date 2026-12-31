# Ripplet examples

Small, complete apps built with [Ripplet](https://github.com/irah02/ripplet), a
reactive framework for [GPUI](https://www.gpui.rs). Each example is one file
and shows a few features working together.

| | |
|---|---|
| ![Todos](docs/todos.png) | ![Planetary](docs/showcase.png) |
| ![Sign up](docs/signup.png) | ![People](docs/big_list.png) |
| ![Board](docs/board.png) | ![Poster](docs/poster.png) |

## Run

```sh
git clone https://github.com/irah02/ripplet-examples && cd ripplet-examples
cargo run --example todos
```

| Example | What it shows |
|---|---|
| [`counter`](examples/counter.rs) | Signals, derived values, effects, and one component used twice with a static and a reactive prop |
| [`todos`](examples/todos.rs) | TodoMVC: saved state, keyed and cached rows, derived filtering, and every action as a command with a shortcut, palette entry and undo |
| [`signup`](examples/signup.rs) | Form validation with built-in and custom rules, a password meter, select, switch, checkbox |
| [`big_list`](examples/big_list.rs) | 100,000 rows sorted, and filtered as you type, with `virtual_list` (try `--release`) |
| [`showcase`](examples/showcase.rs) | Routing with a layout, URL params and query, async data with reload, shared and saved state through context |
| [`board`](examples/board.rs) | A kanban board: drag and drop, commands, undo, and control by AI agents over MCP |
| [`poster`](examples/poster.rs) | A poster generator: `#[derive(FieldStore, Inspect)]` makes the controls, the drawing is painted on the GPU |

Each example also has headless UI tests, at the end of its file:

```sh
cargo test --examples
```

## Apps

Two larger apps live in [`apps/`](apps), each with headless UI tests (`cargo test --workspace`):

| App | What it shows |
|---|---|
| [Notes](apps/notes) (`cargo run -p ripplet-notes`) | Notes saved as you type, live search, a virtual list sidebar, keyed editors, context menus and toasts. Every action is a command with a shortcut, menu item, palette entry and undo, and AI agents can use the app over MCP (`notes --mcp`) |
| [Files](apps/files) (`cargo run -p ripplet-files -- [folder]`) | A file browser: folders listed on background threads, a reducer for back/forward history, breadcrumbs, keyboard navigation, a filter, hidden files, image and text previews |

Bigger still: [Quire](https://github.com/irah02/quire), a PDF reader,
[Prism](https://github.com/irah02/prism), a layered image editor, and
[Solar System](https://github.com/irah02/solar-explorer), a 3D orrery.

The examples use the latest [Ripplet](https://crates.io/crates/ripplet) from crates.io (3.0). The
first build compiles GPUI and takes a few minutes.

## Working on Ripplet itself

To build these examples against a local checkout of the framework, clone it
next to this repository and copy the override:

```sh
cp .cargo/config.toml.example .cargo/config.toml   # uses ../ripplet
```

## Fonts

[Instrument Serif](https://github.com/Instrument/instrument-serif) and
[IBM Plex Mono](https://github.com/IBM/plex), both under the SIL Open Font
License (see `assets/fonts/`).

## License

MIT or Apache-2.0, at your option.
