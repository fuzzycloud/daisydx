use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut code = use_signal(String::new);
    rsx! {
    div { class: "example-stack",
     Otp { label: "Six-digit verification code", length: 6, value: code(), variants: vec![OtpVariant::Primary], name: "code", required: true,
      oninput: move |event: FormEvent| code.set(event.value()) }
     p { role: "status", "Code entered: {code}" }
    }
    }
}
