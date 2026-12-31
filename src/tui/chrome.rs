//! The shared look of my TUIs, taken from spyglass: a one-row header and footer on `surface`,
//! square-bordered panes on `bg`, and one selection style and set of health marks.
//!
//! ```ignore
//! use palette::tui::chrome;
//! let [header, body, footer] = chrome::frame(f, f.area());
//! f.render_widget(chrome::bar(chrome::header("myapp", [Line::from("ctx")])), header);
//! f.render_widget(List::new(items).block(chrome::block(" Items ", focused)), body);
//! f.render_widget(chrome::bar(chrome::hints("hnei move  q quit")), footer);
//! ```
//!
//! Everything reads the live theme, so a frame drawn after a reload uses the new colours.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use tracing::Level;

use super::*;

/// How long a warning or error stays in the footer before the hints come back.
pub const PROBLEM_SECS: u64 = 30;

/// Body text on the background: the base style of every pane.
pub fn base() -> Style {
    Style::new().fg(fg()).bg(bg())
}

/// Fills `area` with the base style and splits it into a one-row header, the body and a one-row
/// footer.
pub fn frame(f: &mut Frame, area: Rect) -> [Rect; 3] {
    f.render_widget(Block::new().style(base()), area);
    Layout::vertical([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)]).areas(area)
}

/// A pane: square borders, `accent` when focused and `selection` otherwise, on the background.
/// Pass titles with their own padding (`" Logs "`), as spans if parts need their own colour.
pub fn block<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    Block::new()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(border(focused)))
        .title(title)
        .style(base())
}

/// The border colour of a pane: `accent` when focused, `selection` otherwise.
pub fn border(focused: bool) -> Color {
    if focused { accent() } else { selection() }
}

/// A pane title, bold and padded: ` text `.
pub fn title(text: impl AsRef<str>) -> Span<'static> {
    Span::styled(format!(" {} ", text.as_ref()), Style::new().add_modifier(Modifier::BOLD))
}

/// The selected row of a list or table: bold on `selection` in the focused pane and on `surface`
/// elsewhere. The row keeps its own foreground, so colour-coded rows stay readable.
pub fn selected(focused: bool) -> Style {
    Style::new().bg(if focused { selection() } else { surface() }).add_modifier(Modifier::BOLD)
}

/// The separator between header segments.
pub fn sep() -> Span<'static> {
    Span::styled(" │ ", Style::new().fg(muted()))
}

/// The app's name, first in the header.
pub fn app_name(name: &str) -> Span<'static> {
    Span::styled(format!(" {name}"), Style::new().fg(highlight()).add_modifier(Modifier::BOLD))
}

/// A header line: the app's name, then each segment after a separator.
pub fn header<'a>(app: &str, segments: impl IntoIterator<Item = Line<'a>>) -> Line<'a> {
    let mut spans = vec![app_name(app)];
    for seg in segments {
        spans.push(sep());
        spans.extend(seg.spans);
    }
    Line::from(spans)
}

/// A header or footer bar: one line on `surface`.
pub fn bar<'a>(line: impl Into<Line<'a>>) -> Paragraph<'a> {
    Paragraph::new(line.into()).style(Style::new().fg(fg()).bg(surface()))
}

/// Key hints for the footer, in `subtle`.
pub fn hints(text: impl AsRef<str>) -> Line<'static> {
    Line::from(Span::styled(format!(" {}", text.as_ref()), Style::new().fg(subtle())))
}

/// The footer's warning or error line, shown in place of the hints for [`PROBLEM_SECS`]:
/// ` 14:02:11 WARN text`. `at` is the time, already formatted.
pub fn problem(at: &str, level: Level, text: impl Into<String>) -> Line<'static> {
    let c = if level == Level::ERROR { error() } else { warn() };
    Line::from(vec![
        Span::styled(format!(" {at} {level} "), Style::new().fg(c).add_modifier(Modifier::BOLD)),
        Span::styled(text.into(), Style::new().fg(c)),
    ])
}

/// A health mark. Apps map their own states onto these.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mark {
    /// `●` in `ok`.
    Ok,
    /// `○` in `muted`: finished, nothing left to watch.
    Done,
    /// `◌` in `subtle`: not known yet.
    Unknown,
    /// `▲` in `warn`.
    Warn,
    /// `✖` in `error`.
    Err,
}

impl Mark {
    pub const fn glyph(self) -> &'static str {
        match self {
            Mark::Ok => "●",
            Mark::Done => "○",
            Mark::Unknown => "◌",
            Mark::Warn => "▲",
            Mark::Err => "✖",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Mark::Ok => ok(),
            Mark::Done => muted(),
            Mark::Unknown => subtle(),
            Mark::Warn => warn(),
            Mark::Err => error(),
        }
    }

    pub fn span(self) -> Span<'static> {
        Span::styled(self.glyph(), Style::new().fg(self.color()))
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    fn render(focused: bool) -> ratatui::buffer::Buffer {
        let mut t = Terminal::new(TestBackend::new(12, 5)).unwrap();
        t.draw(|f| {
            let [h, body, foot] = frame(f, f.area());
            f.render_widget(bar(header("app", [Line::from("ctx")])), h);
            f.render_widget(block(" P ", focused), body);
            f.render_widget(bar(hints("q quit")), foot);
        })
        .unwrap();
        t.backend().buffer().clone()
    }

    #[test]
    fn frame_has_bars_and_square_pane() {
        let b = render(true);
        assert_eq!(b[(0, 0)].bg, surface());
        assert_eq!(b[(1, 0)].symbol(), "a");
        assert_eq!(b[(4, 0)].symbol(), " ");
        assert_eq!(b[(5, 0)].symbol(), "│");
        assert_eq!(b[(0, 1)].symbol(), "┌", "square corners, not rounded");
        assert_eq!(b[(0, 1)].fg, accent());
        assert_eq!(b[(0, 4)].bg, surface());
        assert_eq!(b[(1, 4)].fg, subtle());
    }

    #[test]
    fn unfocused_border_is_selection() {
        assert_eq!(render(false)[(0, 1)].fg, selection());
    }

    #[test]
    fn selected_keeps_the_row_foreground() {
        assert_eq!(selected(true).bg, Some(selection()));
        assert_eq!(selected(false).bg, Some(surface()));
        assert_eq!(selected(true).fg, None);
    }

    #[test]
    fn problem_colour_follows_level() {
        assert_eq!(problem("t", Level::ERROR, "x").spans[1].style.fg, Some(error()));
        assert_eq!(problem("t", Level::WARN, "x").spans[1].style.fg, Some(warn()));
    }
}
