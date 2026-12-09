# Ripplet examples

Small, complete apps built with [Ripplet](https://github.com/irah02/ripplet), a
reactive framework for [GPUI](https://www.gpui.rs). Each example is one file
and shows a few features working together.

| | |
|---|---|
| ![Todos](docs/todos.png) | ![Planetary](docs/showcase.png) |
| ![Sign up](docs/signup.png) | ![People](docs/big_list.png) |

## Run

```sh
git clone https://github.com/irah02/ripplet-examples && cd ripplet-examples
cargo run --example todos
```

| Example | What it shows |
|---|---|
| [`counter`](examples/counter.rs) | Signals, derived values, effects, and one component used twice with a static and a reactive prop |
| [`todos`](examples/todos.rs) | TodoMVC: persisted state, keyed and cached rows, derived filtering, a confirm dialog, toasts, shortcuts |
| [`signup`](examples/signup.rs) | Form validation with built-in and custom rules, select, switch, checkbox |
| [`big_list`](examples/big_list.rs) | 100,000 rows filtered as you type with `virtual_list` (try `--release`) |
| [`showcase`](examples/showcase.rs) | Routing with a layout, URL params and query, async data with reload, shared state through context |

The first build compiles GPUI and takes a few minutes.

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
