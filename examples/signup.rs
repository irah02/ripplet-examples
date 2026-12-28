//! `cargo run --example signup`
//!
//! A validated form: text inputs, a password meter, select, switch, checkbox,
//! and a toast on success. Errors appear once a field is edited or submit is
//! attempted.

use ripplet::prelude::*;

const SERIF: &str = "Instrument Serif";

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Hobby,
    Pro,
    Team,
}

/// How hard a password is to guess, 0 to 4: a point for length, twice, and
/// for mixing in digits and other signs.
fn strength(password: &str) -> usize {
    let length = password.chars().count();
    let any = |f: fn(&char) -> bool| password.chars().any(|c| f(&c));
    let points = [
        length >= 8,
        length >= 12,
        any(char::is_ascii_digit) && any(|c| c.is_alphabetic()),
        any(|c| !c.is_alphanumeric()) || (any(|c| c.is_uppercase()) && any(|c| c.is_lowercase())),
    ];
    // Nothing makes up for a short one.
    if length < 8 { usize::from(length > 0) } else { points.iter().filter(|p| **p).count() }
}

fn meter(strength: usize) -> impl IntoElement {
    let t = use_theme();
    let (label, colour) = match strength {
        0 => ("", t.border),
        1 => ("Weak", t.danger),
        2 => ("Fair", hsla(0.09, 0.8, 0.5, 1.)),
        3 => ("Good", hsla(0.4, 0.45, 0.42, 1.)),
        _ => ("Strong", hsla(0.4, 0.6, 0.32, 1.)),
    };
    ui::row()
        .h(px(14.))
        .gap_1()
        .children((0..4).map(|i| {
            div().flex_1().h(px(3.)).rounded_full().bg(if i < strength { colour } else { t.border })
        }))
        .child(div().w(px(48.)).text_right().text_xs().text_color(t.muted).child(label))
}

fn main() {
    App::new("Sign up")
        .app_id("dev.ripplet.examples.Signup")
        .size(900., 640.)
        .theme(Theme::light())
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/InstrumentSerif-Italic.ttf"))
        .run(app);
}

fn app() -> Component {
    component(|| {
        let form = form();
        let name = form.field(signal(String::new()), [rules::required("Tell us your name")]);
        let email = form.field(signal(String::new()), [rules::required("We need an email"), rules::email()]);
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
        let guess = derived(move || password.value.with(|p| strength(p)));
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
                .child(field(
                    "Name",
                    text_input(name.value).key("name").placeholder("Ada Lovelace").autofocus(),
                    name.error(),
                ))
                .child(field(
                    "Email",
                    text_input(email.value)
                        .key("email")
                        .placeholder("ada@example.com")
                        // Pasted addresses often bring a space along.
                        .on_blur(move |v| email.value.set(v.trim().to_string())),
                    email.error(),
                ))
                .child(field(
                    "Password",
                    ui::column()
                        .gap_2()
                        .child(
                            text_input(password.value)
                                .key("password")
                                .password()
                                .on_submit(move |_| submit()),
                        )
                        .child(meter(guess.get())),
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
                        .child(switch("digest", digest).aria_label("Weekly digest")),
                )
                .child(field("", checkbox("terms", terms.value, "I accept the terms"), terms.error()))
                .child(
                    ui::button("submit", "Create account", Variant::Primary)
                        .on_click(move |_, _, _| submit()),
                );

            ui::page()
                .justify_center()
                .items_center()
                .child(div().flex().gap_16().px_12().w_full().max_w(px(860.)).child(pitch).child(fields))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ripplet::testing::{click, mount_app, press, type_text};

    #[test]
    fn long_mixed_passwords_score_best() {
        let scores = ["", "abc1!", "password", "password1", "Password1", "Correct-Horse-9"].map(strength);
        assert_eq!(scores, [0, 1, 1, 2, 3, 4]);
    }

    #[gpui::test]
    fn a_filled_form_welcomes_you(cx: &mut gpui::TestAppContext) {
        let cx = mount_app(cx, app);
        // Only the active window reports that a field loses focus.
        cx.update(|window, _| window.activate_window());
        // Tab goes from field to field; leaving the email tidies it.
        type_text(cx, "Ada");
        press(cx, "tab");
        type_text(cx, " ada@example.com ");
        press(cx, "tab");
        type_text(cx, "Correct-Horse-9");
        click(cx, "submit");
        assert!(untrack(toast::current).is_empty(), "the terms are still to be accepted");
        click(cx, "terms");
        click(cx, "submit");
        let said = untrack(toast::current);
        assert_eq!(said.len(), 1);
        assert!(said[0].message.contains("Ada"));
    }
}
