use crate::app::{Action, App, Tab};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs, Wrap},
};

const TABS: [(Tab, &str); 3] = [
    (Tab::Devices, "[1] Devices"),
    (Tab::Scan, "[2] Scan"),
    (Tab::Test, "[3] Test"),
];

fn empty_message(tab: Tab) -> &'static str {
    // Truthful: nothing here can be loaded yet, so no key is offered.
    match tab {
        Tab::Devices => "No devices to show. Router login is not built yet.",
        Tab::Scan => "No scan results. Channel scan is not built yet.",
        Tab::Test => "No test results. Speed and ping test is not built yet.",
    }
}

fn hints() -> String {
    let mut h: Vec<String> = Action::ALL
        .iter()
        .map(|(key, action)| format!("{key} {action:?}"))
        .collect();
    h.push("q Quit".into());
    h.join("  ")
}

fn boxed(app: &App) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(app.theme.muted))
}

pub fn draw(frame: &mut Frame, app: &App) {
    let t = &app.theme;
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(t.background).fg(t.foreground)),
        area,
    );

    // Footer grows when status + hints do not fit one line (80x24 needs two).
    let inner = usize::from(area.width.saturating_sub(2).max(1));
    let hints = hints();
    let status_len = app.status.chars().count();
    let one_line = status_len + 4 + hints.chars().count() <= inner;
    let rows = if one_line {
        1
    } else {
        (status_len + 2).div_ceil(inner) + (hints.chars().count() + 1).div_ceil(inner)
    };
    let footer_h = (rows as u16 + 2).min(area.height.saturating_sub(9));

    let [header, tabs, main, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Length(footer_h),
    ])
    .areas(area);

    let bold = |c| Style::default().fg(c).add_modifier(Modifier::BOLD);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                concat!(" LARSYNC v", env!("CARGO_PKG_VERSION"), " "),
                bold(t.accent),
            ),
            Span::raw(" "),
            Span::styled(
                " No router ",
                Style::default()
                    .bg(t.muted)
                    .fg(t.background)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("   "),
            Span::styled("Router: not connected", Style::default().fg(t.foreground)),
        ]))
        .block(boxed(app)),
        header,
    );

    frame.render_widget(
        Tabs::new(TABS.map(|(_, name)| name))
            .select(TABS.iter().position(|(tab, _)| *tab == app.tab))
            .style(Style::default().fg(t.muted))
            .highlight_style(bold(t.accent))
            .divider(Span::styled("  │  ", Style::default().fg(t.muted)))
            .block(boxed(app)),
        tabs,
    );

    let title = TABS.iter().find(|(tab, _)| *tab == app.tab).unwrap().1;
    let title = format!(" {} ", title.split_once("] ").unwrap().1);
    let block = boxed(app).title(title);
    if app.tab == Tab::Devices && !app.devices.is_empty() {
        let rows = app.devices.iter().map(|d| {
            Row::new([
                Cell::from(d.name.clone()).style(Style::default().fg(t.foreground)),
                Cell::from(d.band.clone()).style(Style::default().fg(t.muted)),
                Cell::from(d.link_mbps.to_string()).style(Style::default().fg(t.foreground)),
                Cell::from(d.signal_dbm.to_string()).style(Style::default().fg(t.foreground)),
                Cell::from(d.online.clone()).style(Style::default().fg(t.muted)),
            ])
        });
        let header = Row::new(["Name", "Band", "Link speed Mbps", "Signal dBm", "Online"])
            .style(bold(t.accent));
        frame.render_widget(
            Table::new(
                rows,
                [
                    Constraint::Fill(2),
                    Constraint::Fill(1),
                    Constraint::Length(16),
                    Constraint::Fill(1),
                    Constraint::Fill(1),
                ],
            )
            .header(header)
            .block(block),
            main,
        );
    } else {
        frame.render_widget(
            Paragraph::new(format!("\n{}", empty_message(app.tab)))
                .style(Style::default().fg(t.muted))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true })
                .block(block),
            main,
        );
    }

    let status = Span::styled(
        format!(" {} ", app.status),
        Style::default().fg(t.foreground),
    );
    let sep = Span::styled("│ ", Style::default().fg(t.muted));
    let hint = Span::styled(hints, Style::default().fg(t.muted));
    let text = if one_line {
        vec![Line::from(vec![status, sep, hint])]
    } else {
        // Hints stay on their own line so no hint is split across a wrap.
        vec![Line::from(status), Line::from(vec![Span::raw(" "), hint])]
    };
    frame.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .block(boxed(app)),
        footer,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::Device;
    use ratatui::{Terminal, backend::TestBackend};

    fn screen(app: &App, w: u16, h: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal.draw(|f| draw(f, app)).unwrap();
        terminal.backend().to_string()
    }

    fn has(screen: &str, texts: &[&str]) {
        for text in texts {
            assert!(screen.contains(text), "missing {text}:\n{screen}");
        }
    }

    #[test]
    fn shows_devices_and_all_buttons() {
        let mut app = App::default();
        app.devices.push(Device {
            name: "test-phone".into(),
            band: "5G".into(),
            link_mbps: 173,
            signal_dbm: -52,
            online: "0h 40m".into(),
        });
        has(
            &screen(&app, 80, 24),
            &[
                "LARSYNC v",
                "No router",
                "Router: not connected",
                "[1] Devices",
                "│",
                "[2] Scan",
                "[3] Test",
                "test-phone",
                "173",
                "-52",
                "Link speed Mbps",
                "t Test  s Scan  f Fix  d Devices  g Game  u Undo  q Quit",
                "Not connected to a router.",
            ],
        );
    }

    #[test]
    fn empty_state_per_tab_and_footer_fits_80x24() {
        let mut app = App::default();
        for tab in [Tab::Devices, Tab::Scan, Tab::Test] {
            app.tab = tab;
            app.status = "Scan is not built yet.".into();
            let s = screen(&app, 80, 24);
            let words = empty_message(tab).split_whitespace().last().unwrap();
            has(
                &s,
                &[
                    words,
                    "Scan is not built yet.",
                    "q Quit",
                    "u Undo",
                    "d Devices",
                ],
            );
        }
        for w in 50..140 {
            has(&screen(&app, w, 24), &["Quit"]);
        }
        // wide: one line footer with the divider
        let s = screen(&app, 140, 30);
        has(&s, &["Scan is not built yet. │ t Test"]);
    }
}
