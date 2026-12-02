use crate::components::ui::sheet::{
    Sheet, SheetBody, SheetContent, SheetContext, SheetDirection, SheetHeader, SheetTitle,
    SheetTrigger,
};
use dioxus::prelude::*;
use icons::{Menu, Moon, Sun};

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
                div { class: "flex items-center gap-2",
                    ThemeToggle {}
                    div { class: "md:hidden",
                        Sheet {
                            SheetTrigger { class: "h-10 w-10 px-0", aria_label: "Open navigation menu", span { "aria-hidden": "true", Menu {} } }
                            SheetContent { direction: SheetDirection::Right,
                                SheetHeader { SheetTitle { "Profile" } }
                                SheetBody { MobileNavLinks {} }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Light/dark toggle: script-driven (same pattern as Sheet) — toggles the
/// `.light` class on <html> (stock Rust/UI light palette) and persists to
/// localStorage. Sun/Moon icons swap via the hidden class.
#[component]
fn ThemeToggle() -> Element {
    let script = r#"(function() {
        const setup = () => {
            const btn = document.getElementById('theme-toggle');
            if (!btn) { setTimeout(setup, 50); return; }
            if (btn.hasAttribute('data-initialized')) return;
            btn.setAttribute('data-initialized', 'true');
            const apply = () => {
                const light = localStorage.getItem('theme') === 'light';
                document.documentElement.classList.toggle('light', light);
                const sun = document.getElementById('theme-icon-sun');
                const moon = document.getElementById('theme-icon-moon');
                if (sun) sun.classList.toggle('hidden', !light);
                if (moon) moon.classList.toggle('hidden', light);
            };
            btn.addEventListener('click', () => {
                localStorage.setItem('theme', document.documentElement.classList.contains('light') ? 'dark' : 'light');
                apply();
            });
            apply();
        };
        if (document.readyState === 'loading') { document.addEventListener('DOMContentLoaded', setup); } else { setup(); }
    })();"#;
    rsx! {
        script { "{script}" }
        button {
            id: "theme-toggle",
            r#type: "button",
            class: "inline-flex h-10 w-10 items-center justify-center rounded-md border border-border transition-colors hover:bg-accent",
            "aria-label": "Toggle light/dark theme",
            span { id: "theme-icon-moon", class: "hidden", "aria-hidden": "true", Moon { class: "h-5 w-5" } }
            span { id: "theme-icon-sun", class: "hidden", "aria-hidden": "true", Sun { class: "h-5 w-5" } }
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
            href: "https://www.amaali7.tech",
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
