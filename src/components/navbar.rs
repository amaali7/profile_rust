use crate::components::ui::sheet::{
    Sheet, SheetBody, SheetContent, SheetContext, SheetDirection, SheetHeader, SheetTitle,
    SheetTrigger,
};
use dioxus::prelude::*;
use icons::Menu;

const ITEMS: &[(&str, &str)] = &[
    ("p.home()", "#Home"),
    ("p.experience()", "#Experience"),
    ("p.skills()", "#Skills"),
    ("p.education()", "#Education"),
    ("p.info()", "#Info"),
];

/// Sticky top navbar: logo + anchor links on desktop, Sheet drawer on mobile.
#[component]
pub fn NavBar() -> Element {
    rsx! {
        header { class: "sticky top-0 z-90 border-b border-border bg-background",
            div { class: "mx-auto flex h-14 max-w-6xl items-center justify-between px-4",
                NavBarLogo {}
                nav { class: "hidden items-center gap-1 md:flex",
                    for (text, link) in ITEMS {
                        a {
                            href: "{link}",
                            class: "rounded-md px-4 py-2 text-sm font-medium text-foreground/70 transition-colors hover:bg-accent hover:text-foreground",
                            "{text}"
                        }
                    }
                }
                div { class: "md:hidden",
                    Sheet {
                        SheetTrigger { class: "h-10 w-10 px-0", Menu {} }
                        SheetContent { direction: SheetDirection::Right,
                            SheetHeader { SheetTitle { "Navigation" } }
                            SheetBody { MobileNavLinks {} }
                        }
                    }
                }
            }
        }
    }
}

/// Mobile nav links; each closes the Sheet on click via data-sheet-close.
#[component]
fn MobileNavLinks() -> Element {
    let ctx = use_context::<SheetContext>();
    rsx! {
        nav { class: "flex flex-col",
            for (text, link) in ITEMS {
                a {
                    href: "{link}",
                    "data-sheet-close": "{ctx.target_id}",
                    class: "rounded-md px-3 py-3 text-base font-medium text-foreground/70 transition-colors hover:bg-accent hover:text-foreground",
                    "{text}"
                }
            }
        }
    }
}

/// Navbar logo linking to the profile repository (code-style, syntax colored).
#[component]
fn NavBarLogo() -> Element {
    rsx! {
        a {
            class: "font-mono text-lg font-bold text-primary transition-transform hover:scale-105",
            target: "_blank",
            href: "https://github.com/amaali7/profile_rust",
            span { class: "text-[#968a83]", "let " }
            "p"
            span { class: "text-[#968a83]", " = " }
            "Profile"
            span { class: "text-[#f0ed53]", "::" }
            span { class: "text-[#7d53f0]", "<" }
            "Me"
            span { class: "text-[#7d53f0]", ">" }
            "()"
            span { class: "text-[#968a83]", ";" }
        }
    }
}
