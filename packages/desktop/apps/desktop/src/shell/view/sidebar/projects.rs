//! Studio's Projects section: the projects Home lists, above the sessions, each with its icon.
//! A row starts a new session in its project, as Home's pencil does. Stock themes don't show it.

use super::*;

/// Rows shown before the list stops, so the sessions below keep their room.
const MAX_ROWS: usize = 6;
/// Its fold state, kept with the list's own section folds.
const FOLD_KEY: &str = "studio-projects";

pub(crate) fn section(s: &App, p: &Pal) -> Option<El> {
    let studio = p.studio?;
    let projects = s.used_projects();
    if projects.is_empty() {
        return None;
    }
    // Subscribe to async project-icon loads, as the session rows do.
    let _ = &*s.appearance_state.icons;
    let collapsed = crate::shell::navigation::state(s).collapsed.contains(FOLD_KEY);
    // The heading folds the list, as Recent's does; + beside it adds a project.
    let head = row()
        .key("sidebar-projects-head")
        .w_full()
        .h(28.0)
        .pl(8.0)
        .pr(2.0)
        .gap(4.0)
        .center_y()
        .radius(6.0)
        .role("button")
        .expanded(!collapsed)
        .hover(p.hover)
        .hover_motion(INSTANT, INSTANT)
        .on_press(|s: &mut App, tx: &mut Tx| {
            tx.instant();
            let c = &mut crate::shell::navigation::state_mut(s).collapsed;
            if !c.remove(FOLD_KEY) {
                c.insert(FOLD_KEY.to_owned());
            }
        })
        .child(text(t!("home.projects")).font(TextStyle::new(13.0, 440.0).lh(16.0)).color(p.muted))
        .child(icon(if collapsed { &ic::CHEVRON_RIGHT } else { &ic::CHEVRON_DOWN }, 12.0).color(p.icon_muted))
        .child(el().grow(1.0))
        .child(
            el().key("sidebar-projects-add")
                .role("button")
                .label("Add project")
                .help("Add project")
                .size(24.0, 24.0)
                .radius(6.0)
                .center()
                .hover(p.hover)
                .press(p.pressed)
                .hover_motion(INSTANT, INSTANT)
                .on_press(|s: &mut App, tx: &mut Tx| s.open_project_dialog(tx))
                .child(icon(&ic::PLUS, 14.0).color(p.icon_muted)),
        );
    if collapsed {
        return Some(col().key("sidebar-projects").w_full().mt(16.0).mb(14.0).child(head));
    }
    let rows = projects.into_iter().take(MAX_ROWS).map(|proj| {
        let dir: std::rc::Rc<str> = std::rc::Rc::from(proj.directory.as_str());
        row()
            .key(format!("sidebar-project-{}", proj.directory))
            .role("button")
            .label(proj.name.clone())
            .w_full()
            .h(30.0)
            .px(8.0)
            .gap(8.0)
            .center_y()
            .radius(8.0)
            .focus_inset(p)
            .hover(p.hover)
            .press(p.pressed)
            .hover_motion(INSTANT, INSTANT)
            .child(crate::icons::badge(s, p, Some(proj), &proj.name))
            .child(
                text(proj.name.clone())
                    .font(TextStyle::new(14.0, 440.0).lh(18.0))
                    .color(studio.row_text)
                    .grow(1.0)
                    .shrink()
                    .truncate_fade(),
            )
            .on_press(move |s: &mut App, tx: &mut Tx| s.new_session_in(&dir, tx))
    });
    Some(col().key("sidebar-projects").w_full().mt(16.0).mb(14.0).gap(2.0).child(head).children(rows))
}
