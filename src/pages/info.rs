use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::card::{Card, CardContent, CardFooter, CardHeader, CardTitle};
use dioxus::prelude::*;

/// References and contact information page.
#[component]
pub fn Info() -> Element {
    rsx! {
        section { id: "Info", class: "w-full px-4 py-20",
            SectionTitle { title: "References" }
            div { class: "mx-auto grid max-w-6xl grid-cols-1 justify-center gap-6 md:grid-cols-2",
                ReferenceCard {
                    name: "Alnadhief Hamed Ahmed Alfedeel",
                    position: "Assistant Professor",
                    at: "University of Khartoum",
                    phones: &["+96-65-5961-9769", "+249-124-662-377", "+249-123-816-018"],
                    phone_tels: &["tel:+966559619769", "tel:+249124662377", "tel:+249123816018"],
                    email: "alfaln001@uofk.edu, anadief@gmail.com",
                }
                ReferenceCard {
                    name: "Aymen Hamid",
                    position: "Assistant Professor",
                    at: "University of Khartoum",
                    phones: &["+249-912-253-710"],
                    phone_tels: &["tel:+249912253710"],
                    email: "aymanimh@gmail.com, aihamid@uok.edu",
                }
            }
            div { class: "mx-auto mt-16 max-w-6xl",
                SectionTitle { title: "Contact" }
                Card { class: "mx-auto max-w-xl",
                    CardHeader { CardTitle { class: "font-normal text-primary", "Abdallah Mohamed Adam Ali" } }
                    CardContent { class: "flex flex-col gap-1 text-base",
                        p { class: "text-foreground/90",
                            span { class: "font-medium text-primary", "Title: " }
                            "Geospatial Software Engineer | Rust Backend Engineer"
                        }
                        p { class: "text-foreground/90",
                            span { class: "font-medium text-primary", "Phone: " }
                            a { href: "tel:+201147617586", class: "hover:text-primary", "+20 11 4761 7586" }
                        }
                        p { class: "text-foreground/90",
                            span { class: "font-medium text-primary", "Email: " }
                            a { href: "mailto:amaali1991@gmail.com", class: "hover:text-primary", "amaali1991@gmail.com" }
                        }
                        p { class: "text-foreground/90",
                            span { class: "font-medium text-primary", "Address: " }
                            "Cairo, Egypt"
                        }
                    }
                    CardFooter { class: "flex-wrap gap-2",
                        Button { href: "https://github.com/amaali7", variant: ButtonVariant::Outline, "GitHub" }
                        Button { href: "https://www.linkedin.com/in/abdallah-adam-489aab153", variant: ButtonVariant::Outline, "LinkedIn" }
                        Button { href: "https://geosyntra.org", variant: ButtonVariant::Outline, "GeoSyntra" }
                    }
                }
            }
        }
    }
}

#[component]
fn SectionTitle(title: String) -> Element {
    rsx! {
        h1 {
            class: "mx-auto mt-10 mb-12 w-fit rounded-lg border-2 border-primary px-4 py-2 text-2xl font-light tracking-wide text-primary transition-all hover:scale-110 hover:bg-primary hover:text-primary-foreground first-of-type:mt-0",
            "{title}"
        }
    }
}

#[component]
fn ReferenceCard(
    name: String,
    position: &'static str,
    at: &'static str,
    phones: &'static [&'static str],
    phone_tels: &'static [&'static str],
    email: &'static str,
) -> Element {
    rsx! {
        Card { class: "transition-transform hover:scale-[1.02]",
            CardHeader { CardTitle { class: "font-normal", "{name}" } }
            CardContent { class: "flex flex-col gap-1 text-base",
                p { class: "text-foreground/90",
                    span { class: "font-medium text-primary", "Position: " }
                    "{position}"
                }
                p { class: "text-foreground/90",
                    span { class: "font-medium text-primary", "At: " }
                    "{at}"
                }
                p { class: "text-foreground/90",
                    span { class: "font-medium text-primary", "Phone: " }
                    for (display, tel) in std::iter::zip(phones, phone_tels) {
                        a { href: "{tel}", class: "mr-2 hover:text-primary", "{display}" }
                    }
                }
                p { class: "break-all text-foreground/90",
                    span { class: "font-medium text-primary", "Email: " }
                    "{email}"
                }
            }
        }
    }
}
