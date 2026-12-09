//! `cargo run --example signup`
//!
//! A validated form: text inputs, select, switch, checkbox, and a toast on
//! success. Errors appear once a field is edited or submit is attempted.

use ripplet::prelude::*;

const SERIF: &str = "Instrument Serif";

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Hobby,
    Pro,
    Team,
}

fn main() {
    App::new("Sign up")
        .app_id("dev.ripplet.examples.Signup")
        .size(900., 640.)
        .theme(Theme::light())
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf"))
        .run(|| {
            component(|| {
                let form = form();
                let name = form.field(signal(String::new()), [rules::required("Tell us your name")]);
                let email =
                    form.field(signal(String::new()), [rules::required("We need an email"), rules::email()]);
                let password = form.field(
                    signal(String::new()),
                    [
                        rules::min_len(8, "Use at least 8 characters"),
                        rules::custom(|p: &String| {
                            (!p.chars().any(|c| c.is_ascii_digit())).then(|| "Include a number".into())
                        }),
                    ],
                );
                let terms = form.field(signal(false), [rules::checked("Please accept the terms")]);
                let plan = signal(Plan::Pro);
                let digest = signal(true);

                let submit = move || {
                    form.submit(|| {
                        toast::success(format!("Welcome aboard, {}.", name.get().trim()));
                        for f in [name.value, email.value, password.value] {
                            f.set(String::new());
                        }
                        terms.value.set(false);
                        form.reset();
                    })
                };

                move |_, _| {
                    let t = use_theme();
                    let pitch = div()
                        .w(px(300.))
                        .flex()
                        .flex_col()
                        .gap_5()
                        .child(
                            div()
                                .font_family(SERIF)
                                .text_size(px(46.))
                                .line_height(px(48.))
                                .child("Start keeping field notes."),
                        )
                        .child(div().text_sm().line_height(px(21.)).text_color(t.muted).child(
                            "One place for observations, sketches and the odd measurement. \
                             Free while you try it; cancel any time.",
                        ))
                        .child(
                            div()
                                .font_family(SERIF)
                                .italic()
                                .text_lg()
                                .text_color(t.muted)
                                .child("“The palest ink is better than the best memory.”"),
                        );

                    let fields = div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(field("Name", text_input(name.value).placeholder("Ada Lovelace"), name.error()))
                        .child(field("Email", text_input(email.value).placeholder("ada@example.com"), email.error()))
                        .child(field(
                            "Password",
                            text_input(password.value).password().on_submit(move |_| submit()),
                            password.error(),
                        ))
                        .child(field(
                            "Plan",
                            select(
                                "plan",
                                plan,
                                vec![
                                    (Plan::Hobby, "Hobby · free".into()),
                                    (Plan::Pro, "Pro · $8 a month".into()),
                                    (Plan::Team, "Team · $20 a month".into()),
                                ],
                            ),
                            None,
                        ))
                        .child(
                            ui::row()
                                .justify_between()
                                .py_1()
                                .child(div().text_sm().child("Weekly digest"))
                                .child(switch("digest", digest)),
                        )
                        .child(field("", checkbox("terms", terms.value, "I accept the terms"), terms.error()))
                        .child(
                            ui::button("submit", "Create account", Variant::Primary)
                                .on_click(move |_, _, _| submit()),
                        );

                    ui::page().justify_center().items_center().child(
                        div().flex().gap_16().px_12().w_full().max_w(px(860.)).child(pitch).child(fields),
                    )
                }
            })
        });
}
