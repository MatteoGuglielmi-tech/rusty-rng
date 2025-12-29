use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

use super::app::{App, InputField};

/// Main render function — draws the entire UI
pub fn render(f: &mut Frame, app: &App) {
    let size = f.area();
    let main_area = centered_rect(50, 60, size);

    // Main container block
    let main_block = Block::default()
        .title(" 🎲 Random Number Generator ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    f.render_widget(Clear, main_area);
    f.render_widget(main_block.clone(), main_area);

    let inner = main_block.inner(main_area);

    // Layout: split into vertical chunks
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Lower bound
            Constraint::Length(3), // Upper bound
            Constraint::Length(3), // Hint text
            Constraint::Length(4), // Result
            Constraint::Min(1),    // Help bar
        ])
        .split(inner);

    render_input_field(
        f,
        "Lower Bound",
        &app.lower_input,
        app.active_field == InputField::Lower,
        chunks[0],
    );
    render_input_field(
        f,
        "Upper Bound",
        &app.upper_input,
        app.active_field == InputField::Upper,
        chunks[1],
    );
    render_hint(f, chunks[2]);
    render_result(f, app, chunks[3]);
    render_help(f, chunks[4]);
}

/// Render a single input field with a label
fn render_input_field(f: &mut Frame, label: &str, value: &str, is_active: bool, area: Rect) {
    let style = if is_active {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };

    let block = Block::default()
        .title(format!(" {} ", label))
        .borders(Borders::ALL)
        .border_style(style);

    let paragraph = Paragraph::new(value)
        .style(Style::default().fg(Color::White))
        .block(block);

    f.render_widget(paragraph, area);
}

/// Render the "press Enter" hint
fn render_hint(f: &mut Frame, area: Rect) {
    let hint = Paragraph::new("Press [Enter] or [Space] to generate")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    f.render_widget(hint, area);
}

/// Render the result box (number, error, or placeholder)
fn render_result(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Result ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Magenta));

    let content = if let Some(ref err) = app.error {
        Paragraph::new(err.as_str())
            .style(Style::default().fg(Color::Red))
            .alignment(Alignment::Center)
            .block(block)
    } else if let Some(num) = app.result {
        Paragraph::new(format!("🎯  {}  🎯", num))
            .style(
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center)
            .block(block)
    } else {
        Paragraph::new("—")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center)
            .block(block)
    };

    f.render_widget(content, area);
}

/// Render the help bar at the bottom
fn render_help(f: &mut Frame, area: Rect) {
    let help = Line::from(vec![
        Span::styled("[Tab/↑↓]", Style::default().fg(Color::Cyan)),
        Span::raw(" Switch  "),
        Span::styled("[Enter]", Style::default().fg(Color::Cyan)),
        Span::raw(" Generate  "),
        Span::styled("[q/Esc]", Style::default().fg(Color::Cyan)),
        Span::raw(" Quit"),
    ]);
    let paragraph = Paragraph::new(help).alignment(Alignment::Center);
    f.render_widget(paragraph, area);
}

/// Create a centered rectangle within a parent area
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
