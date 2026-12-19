//! Studio folds code in replies down to a one-line chip ("Python code · 14 lines"), so a reader
//! who doesn't read code sees what was written without the wall of it. Other themes keep the
//! full code block.

use std::sync::atomic::{AtomicBool, Ordering};

use rune::{El, TextStyle, row, text};
use rune_kit::markdown::{FenceContext, install_fence, uninstall_fence};

/// Fence languages Studio folds, and the name each chip shows.
const LANGS: &[(&str, &str)] = &[
    ("python", "Python"), ("py", "Python"), ("javascript", "JavaScript"), ("js", "JavaScript"),
    ("jsx", "JavaScript"), ("mjs", "JavaScript"), ("typescript", "TypeScript"), ("ts", "TypeScript"),
    ("tsx", "TypeScript"), ("rust", "Rust"), ("rs", "Rust"), ("go", "Go"), ("java", "Java"),
    ("kotlin", "Kotlin"), ("swift", "Swift"), ("c", "C"), ("cpp", "C++"), ("c++", "C++"),
    ("csharp", "C#"), ("cs", "C#"), ("ruby", "Ruby"), ("rb", "Ruby"), ("php", "PHP"),
    ("bash", "Shell"), ("sh", "Shell"), ("shell", "Shell"), ("zsh", "Shell"), ("console", "Shell"),
    ("powershell", "PowerShell"), ("ps1", "PowerShell"), ("sql", "SQL"), ("html", "HTML"),
    ("css", "CSS"), ("scss", "CSS"), ("json", "JSON"), ("jsonc", "JSON"), ("yaml", "YAML"),
    ("yml", "YAML"), ("toml", "TOML"), ("xml", "XML"), ("dockerfile", "Dockerfile"),
    ("makefile", "Makefile"), ("lua", "Lua"), ("r", "R"), ("dart", "Dart"), ("scala", "Scala"),
    ("elixir", "Elixir"), ("haskell", "Haskell"), ("vue", "Vue"), ("svelte", "Svelte"),
    ("graphql", "GraphQL"), ("ini", "Config"),
];

static FOLDING: AtomicBool = AtomicBool::new(false);

/// Turns folding on or off, touching the renderers only when that changes.
pub(crate) fn fold(on: bool) {
    if FOLDING.swap(on, Ordering::AcqRel) == on {
        return;
    }
    for (lang, _) in LANGS {
        if on {
            install_fence(*lang, chip);
        } else {
            uninstall_fence(lang);
        }
    }
}

fn chip(src: &str, ctx: &FenceContext<'_>) -> Option<El> {
    let name = LANGS.iter().find(|(l, _)| l.eq_ignore_ascii_case(ctx.language)).map_or("Code", |(_, n)| *n);
    let lines = src.trim_end().lines().count().max(1);
    let label = match () {
        _ if ctx.open => format!("Writing {name} code…"),
        _ if lines == 1 => format!("{name} code · 1 line"),
        _ => format!("{name} code · {lines} lines"),
    };
    Some(
        row()
            .key(format!("studio-code-{}", ctx.index))
            .h(32.0)
            .px(12.0)
            .gap(8.0)
            .center_y()
            .radius(10.0)
            .fill(ctx.ink.alpha(0.06))
            .child(text("</>").font(TextStyle::new(12.0, 600.0)).color(ctx.ink.alpha(0.55)))
            .child(text(label).font(TextStyle::new(13.0, 450.0)).color(ctx.ink.alpha(0.75))),
    )
}
