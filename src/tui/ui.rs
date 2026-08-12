use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

use super::app::{App, Mode, Screen};

const ACCENT: Color = Color::Cyan;
const MUTED: Color = Color::DarkGray;
const OK: Color = Color::Green;
const WARN: Color = Color::Yellow;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header / breadcrumb
            Constraint::Min(3),    // screen body
            Constraint::Length(3), // status / help bar
        ])
        .split(f.area());

    draw_header(f, app, chunks[0]);

    match app.screen {
        Screen::ModeSelect => draw_mode_select(f, app, chunks[1]),
        Screen::CommandList => draw_command_list(f, app, chunks[1]),
        Screen::LocationList => draw_location_list(f, app, chunks[1]),
        Screen::FlagMenu => draw_flag_menu(f, app, chunks[1]),
        Screen::FlagValue => draw_flag_value(f, app, chunks[1]),
        Screen::ArgsInput => draw_args_input(f, app, chunks[1]),
        Screen::Review => draw_review(f, app, chunks[1]),
        Screen::SaveMeta => draw_save_meta(f, app, chunks[1]),
        Screen::Help => draw_help(f, chunks[1]),
    }

    draw_footer(f, app, chunks[2]);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let action = app.current.as_ref().map(|c| c.action.as_str()).unwrap_or("—");
    let location = app
        .draft
        .location
        .as_deref()
        .map(|l| format!("@{l}"))
        .unwrap_or_else(|| "—".to_string());

    let mode = if app.screen == Screen::ModeSelect {
        "—"
    } else {
        match app.mode {
            Mode::OneTime => "one-time",
            Mode::Permanent => "permanent",
        }
    };

    let crumb = format!(
        " SCCE — Interactive Script Builder   |   mode: {}   command: {}   location: {}   chain: {} command(s) ",
        mode,
        action,
        location,
        app.chain.len()
    );

    let block = Block::default().borders(Borders::ALL).style(Style::default().fg(ACCENT));
    let text = Paragraph::new(crumb).block(block);
    f.render_widget(text, area);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let hint = match app.screen {
        Screen::ModeSelect => "↑/↓ select   Enter confirm   ? help   q quit SCCE",
        Screen::CommandList => "↑/↓ select   Enter choose   r review chain   ? help   Esc/q back to menu",
        Screen::LocationList => "↑/↓ select   Enter choose   Esc/q back",
        Screen::FlagMenu => "↑/↓ select   Enter/v set value   space toggle   d remove   Tab/n next   Esc/q back",
        Screen::FlagValue => "type a value, Enter to confirm (empty = boolean flag)   Esc cancel",
        Screen::ArgsInput => "type arguments separated by spaces, \"quote multi-word args\"   Enter confirm   Esc back",
        Screen::Review => match app.mode {
            Mode::OneTime => "↑/↓ select   a add command   d delete   c clear   e execute   ? help   Esc/q back to menu",
            Mode::Permanent => "↑/↓ select   a add command   d delete   c clear   s save as script   ? help   Esc/q back to menu",
        },
        Screen::SaveMeta => "type value   Tab/↓ next field   Shift+Tab/↑ previous field   Enter confirm/next   Esc cancel",
        Screen::Help => "press any key to go back",
    };

    let line = if let Some(status) = &app.status {
        Line::from(vec![Span::styled(status.clone(), Style::default().fg(WARN))])
    } else {
        Line::from(vec![Span::styled(hint, Style::default().fg(MUTED))])
    };

    let block = Block::default().borders(Borders::ALL).title(" status ");
    let widget = Paragraph::new(line).block(block).wrap(Wrap { trim: true });
    f.render_widget(widget, area);
}

fn draw_mode_select(f: &mut Frame, app: &App, area: Rect) {
    let options = [
        (
            "One-time script",
            "Build a command chain and run it immediately. Nothing is saved.",
        ),
        (
            "Permanent script",
            "Build a command chain, then save it as a reusable .scce file (name, glyph, description).",
        ),
        ("Exit", "Quit SCCE."),
    ];

    let items: Vec<ListItem> = options
        .iter()
        .map(|(title, desc)| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{:<18}", title),
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ),
                Span::raw(*desc),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" SCCE — What would you like to do? "),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("➤ ");

    let mut state = ListState::default();
    state.select(Some(app.mode_index));

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_command_list(f: &mut Frame, app: &App, area: Rect) {
    if app.commands.is_empty() {
        let empty = Paragraph::new("No commands are registered.")
            .block(Block::default().borders(Borders::ALL).title(" Select a Command "));
        f.render_widget(empty, area);
        return;
    }

    // Commands arrive pre-sorted by (category, action), so a category
    // header only needs to be inserted whenever the category changes.
    // Headers are display-only — `app.command_index` still indexes into
    // `app.commands` directly, so navigation skips over them for free.
    // `selected_row` tracks where the currently-selected command ends up
    // in the rendered (header-interspersed) list, so highlighting lines up.
    let mut items: Vec<ListItem> = Vec::with_capacity(app.commands.len());
    let mut selected_row = 0usize;
    let mut last_category: Option<&str> = None;

    for (i, c) in app.commands.iter().enumerate() {
        if last_category != Some(c.category.as_str()) {
            items.push(ListItem::new(Line::from(Span::styled(
                format!("── {} ──", c.category),
                Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
            ))));
            last_category = Some(c.category.as_str());
        }

        if i == app.command_index {
            selected_row = items.len();
        }

        items.push(ListItem::new(Line::from(vec![
            Span::styled(format!("{:<6}", c.action), Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
            Span::raw(c.description.clone()),
        ])));
    }

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Select a Command "))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("➤ ");

    let mut state = ListState::default();
    state.select(Some(selected_row));

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_location_list(f: &mut Frame, app: &App, area: Rect) {
    let Some(def) = &app.current else {
        return;
    };

    let mut items = vec![ListItem::new(Line::from(vec![Span::styled(
        format!("{:<6}", "none"),
        Style::default().fg(MUTED),
    ), Span::raw("Default to current working directory")]))];

    for loc in &def.locations {
        items.push(ListItem::new(Line::from(vec![
            Span::styled(format!("@{:<5}", loc.glyph), Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
            Span::raw(loc.description.clone()),
        ])));
    }

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Select a Location for '{}' ", def.action)),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("➤ ");

    let mut state = ListState::default();
    state.select(Some(app.location_index));

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_flag_menu(f: &mut Frame, app: &App, area: Rect) {
    let Some(def) = &app.current else {
        return;
    };

    if def.flags.is_empty() {
        let empty = Paragraph::new("This command has no flags. Press Tab/n to continue.")
            .block(Block::default().borders(Borders::ALL).title(" Flags "));
        f.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = def
        .flags
        .iter()
        .zip(app.flag_states.iter())
        .map(|(flag, state)| {
            let (marker, color) = if state.added { ("[x]", OK) } else { ("[ ]", MUTED) };
            let value = state
                .value
                .as_deref()
                .map(|v| format!("={v}"))
                .unwrap_or_default();

            ListItem::new(Line::from(vec![
                Span::styled(format!("{marker} "), Style::default().fg(color)),
                Span::styled(format!("-{}{}", flag.glyph, value), Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)),
                Span::raw(format!("  {}", flag.description)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Flags for '{}' ", def.action)),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("➤ ");

    let mut state = ListState::default();
    state.select(Some(app.flag_index));

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_flag_value(f: &mut Frame, app: &App, area: Rect) {
    let flag_name = app
        .current
        .as_ref()
        .zip(app.pending_flag)
        .and_then(|(def, idx)| def.flags.get(idx))
        .map(|f| f.glyph.clone())
        .unwrap_or_default();

    let prompt = format!("Enter value for -{flag_name} (leave empty for a boolean flag):");
    let input_line = format!("{}▏", app.input);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(3)])
        .split(area);

    let prompt_widget = Paragraph::new(prompt).block(Block::default().borders(Borders::ALL).title(" Flag Value "));
    f.render_widget(prompt_widget, layout[0]);

    let input_widget = Paragraph::new(input_line).block(Block::default().borders(Borders::ALL).title(" Input "));
    f.render_widget(input_widget, layout[1]);
}

fn draw_args_input(f: &mut Frame, app: &App, area: Rect) {
    let action = app.current.as_ref().map(|c| c.action.as_str()).unwrap_or("");
    let prompt = format!(
        "Arguments for '{action}' — space-separated, use \"quotes\" for multi-word args:"
    );
    let input_line = format!("{}▏", app.input);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(3)])
        .split(area);

    let prompt_widget = Paragraph::new(prompt)
        .block(Block::default().borders(Borders::ALL).title(" Arguments "))
        .wrap(Wrap { trim: true });
    f.render_widget(prompt_widget, layout[0]);

    let input_widget = Paragraph::new(input_line).block(Block::default().borders(Borders::ALL).title(" Input "));
    f.render_widget(input_widget, layout[1]);
}

fn draw_review(f: &mut Frame, app: &App, area: Rect) {
    if app.chain.is_empty() {
        let empty = Paragraph::new("No commands in the chain yet. Press 'a' to add one.")
            .block(Block::default().borders(Borders::ALL).title(" Script Chain "));
        f.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = app
        .chain
        .iter()
        .enumerate()
        .map(|(i, cmd)| {
            ListItem::new(Line::from(vec![
                Span::styled(format!("{:>2}. ", i + 1), Style::default().fg(MUTED)),
                Span::styled(cmd.to_syntax(), Style::default().fg(ACCENT)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Script Chain "))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("➤ ");

    let mut state = ListState::default();
    state.select(Some(app.review_index));

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_save_meta(f: &mut Frame, app: &App, area: Rect) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3); 3])
        .split(area);

    let fields = [
        ("Name (optional, defaults to glyph)", app.save_name.as_str()),
        ("Glyph (required, e.g. sp)", app.save_glyph.as_str()),
        ("Description (optional)", app.save_description.as_str()),
    ];

    for (i, (label, value)) in fields.iter().enumerate() {
        let active = app.save_field == i;
        let display = if active {
            format!("{value}▏")
        } else {
            value.to_string()
        };
        let style = if active {
            Style::default().fg(ACCENT)
        } else {
            Style::default().fg(MUTED)
        };
        let block = Block::default().borders(Borders::ALL).title(format!(" {label} "));
        let widget = Paragraph::new(display).style(style).block(block);
        f.render_widget(widget, layout[i]);
    }
}

fn draw_help(f: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from("SCCE Interactive Script Builder — Keybindings"),
        Line::from(""),
        Line::from("SCCE never exits on its own — Esc/q always step back one level."),
        Line::from("The only way to quit is 'Exit' (or 'q') on the mode menu."),
        Line::from(""),
        Line::from("Mode menu:     ↑/↓ navigate · Enter confirm · q quit SCCE"),
        Line::from("Command list:  ↑/↓ navigate · Enter select · r review chain · Esc/q back to menu"),
        Line::from("Location list: ↑/↓ navigate · Enter select · Esc/q back"),
        Line::from("Flag menu:     ↑/↓ navigate · Enter/v set value · space toggle boolean flag"),
        Line::from("               d remove flag · Tab/n continue to arguments · Esc/q back"),
        Line::from("Flag value:    type to enter a value · Enter confirm · Esc cancel"),
        Line::from("Arguments:     type args separated by spaces (\"quote\" multi-word) · Enter confirm"),
        Line::from("Review:        ↑/↓ navigate · a add another command · d delete selected"),
        Line::from("               c clear chain · e execute (one-time) / s save (permanent)"),
        Line::from("               Esc/q back to menu (chain is kept)"),
        Line::from("Save script:   type into the active field · Tab/Shift+Tab switch fields"),
        Line::from("               Enter confirm/next field · Esc cancel back to review"),
        Line::from(""),
        Line::from("After a chain runs or a script is saved, the builder resets and"),
        Line::from("returns to the mode menu automatically."),
        Line::from(""),
        Line::from("Press any key to return."),
    ];

    let widget = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title(" Help "))
        .wrap(Wrap { trim: true });

    f.render_widget(widget, area);
}
