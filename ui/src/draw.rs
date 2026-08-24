use interpreter::{InterpreterStatus, Snapshot};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

pub(crate) fn draw(frame: &mut Frame, snapshot: &Snapshot) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8), // program
            Constraint::Min(0),    // middle panels
            Constraint::Length(10), // output
            Constraint::Length(1), // status bar
        ])
        .split(frame.area());

    // ── Middle: tape | info ──
    let middle = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(outer[1]);

    // ── Program panel ──
    {
        let mut t = snapshot.program.clone();
        t.retain(|f| !f.is_whitespace());
        let prog_bytes = t.as_bytes();

        // let start = snapshot.pc.saturating_sub(30);
        // let end = (snapshot.pc + 50).min(prog_bytes.len());
        let mut current: usize = 0;
        
        snapshot.uncompressed_lengths.iter().enumerate().for_each(|(i,f)| {
            if i < snapshot.pc {
                current += f
            }
        });

        let mut start: usize = current;

        let mut start_lengths = snapshot.uncompressed_lengths[0..snapshot.pc].to_vec();
        start_lengths.reverse();

        start_lengths.iter().for_each(|f| {
            if start+60 > current {
                start -= f;
            }
        });

        let mut end: usize = current;

        let end_lengths = snapshot.uncompressed_lengths[snapshot.pc..snapshot.uncompressed_lengths.len()].to_vec();

        end_lengths.iter().for_each(|f| {
            if end < current+60 {
                end += f
            }
        });

        let spans: Vec<Span> = (start..end)
            .map(|i| {
                let ch = prog_bytes[i] as char;

                // if i == snapshot.pc {
                if i == current {
                    Span::styled(
                        format!("{}", ch),
                        Style::default()
                            .fg(Color::Black)
                            .bg(Color::Red)
                            .add_modifier(Modifier::BOLD),
                    )
                } else if i < current {
                    Span::styled(format!("{}", ch), Style::default().fg(Color::DarkGray))
                } else {
                    Span::styled(format!("{}", ch), Style::default().fg(Color::Gray))
                }
            })
            .collect();

        let line = Line::from(spans);
        let current_line = Line::from(Span::raw(format!("{:?}", snapshot.parsed_program[snapshot.pc.min(snapshot.parsed_program.len()-1)])));
        // let amount = Line::from(Span::raw(format!("{:?}", snapshot.uncompressed_lengths[snapshot.pc])));
        let amount = Line::from(Span::raw(format!("{:?}", current)));

        let text = vec![
            line,
            current_line,
            amount
        ];

        let para =
            Paragraph::new(text).block(Block::default().borders(Borders::ALL).title(" program "));
        frame.render_widget(para, outer[0]);
    }

    // ── Tape panel ──
    {
        let tape_window = 12usize;
        let start = snapshot.pointer.saturating_sub(tape_window / 2);
        let end = (start + tape_window).min(snapshot.tape.len());

        // Top row: cell values
        let val_spans: Vec<Span> = (start..end)
            .flat_map(|i| {
                let val = snapshot.tape[i];
                let style = if i == snapshot.pointer {
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
                } else if val != 0 {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default().fg(Color::DarkGray)
                };
                vec![Span::styled(format!("[{:3}]", val), style), Span::raw(" ")]
            })
            .collect();

        // Bottom row: ascii chars
        let char_spans: Vec<Span> = (start..end)
            .flat_map(|i| {
                let val = snapshot.tape[i];
                let ch = if val.is_ascii_graphic() {
                    val as char
                } else {
                    '·'
                };
                let style = if i == snapshot.pointer {
                    Style::default().fg(Color::Red)
                } else {
                    Style::default().fg(Color::DarkGray)
                };
                vec![Span::styled(format!(" {:^4} ", ch), style)]
            })
            .collect();

        // Pointer indicator row
        let ptr_spans: Vec<Span> = (start..end)
            .flat_map(|i| {
                if i == snapshot.pointer {
                    vec![Span::styled("  ▲", Style::default().fg(Color::Red))]
                } else {
                    vec![Span::raw("      ")]
                }
            })
            .collect();

        let index_spans: Vec<Span> = (start..end)
            .flat_map(|i| {
                vec![Span::raw(format!("{:^6}", i))]
            })
            .collect();

        let text = vec![
            Line::from(val_spans),
            Line::from(char_spans),
            Line::from(ptr_spans),
            Line::from(index_spans),
        ];

        let para =
            Paragraph::new(text).block(Block::default().borders(Borders::ALL).title(" tape "));
        frame.render_widget(para, middle[0]);
    }

    // ── Info panel ──
    {
        let mode_color = match snapshot.mode {
            InterpreterStatus::Paused => Color::Cyan,
            InterpreterStatus::Running => Color::Green,
            InterpreterStatus::Finished => Color::Yellow,
            InterpreterStatus::WaitingForInput => Color::Red,
        };

        let input_queue: String = if snapshot.input_queue.is_empty() {
            "  empty".to_string()
        } else {
            snapshot
                .input_queue
                .iter()
                .map(|p| format!("  → [{}]", p))
                .collect::<Vec<_>>()
                .join("\n")
        };

        let text = vec![
            Line::from(vec![
                Span::styled("mode   ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{}", snapshot.mode),
                    Style::default().fg(mode_color).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("pc     ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{}", snapshot.pc),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(vec![
                Span::styled("ptr    ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{}", snapshot.pointer),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(vec![
                Span::styled("steps  ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!("{}", snapshot.step_count),
                    Style::default().fg(Color::White),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                "Input Queue:",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::styled(input_queue, Style::default().fg(Color::Gray))),
        ];

        let para =
            Paragraph::new(text).block(Block::default().borders(Borders::ALL).title(" info "));
        frame.render_widget(para, middle[1]);
    }

    // ── Output panel ──
    {
        let out = String::from_utf8_lossy(&snapshot.output).to_string();
        let para = Paragraph::new(out.clone())
            .style(Style::default().fg(Color::Cyan))
            .wrap(Wrap { trim: false })
            .block(Block::default().borders(Borders::ALL).title(" output "))
            .scroll(((out.split("\n").collect::<Vec<_>>().len() as u16).saturating_sub(7),0));
        frame.render_widget(para, outer[2]);
    }

    // ── Status bar ──
    {
        let (mode_label, mode_color) = match snapshot.mode {
            InterpreterStatus::Finished => (" DONE ", Color::Yellow),
            InterpreterStatus::Paused => (" STEP ", Color::Cyan),
            InterpreterStatus::Running => (" RUN ", Color::Green),
            InterpreterStatus::WaitingForInput => (" INPUT ", Color::Red),
        };

        let keys = Line::from(vec![
            key_hint("→", "step"),
            key_hint("r", "run"),
            key_hint("q", "quit"),
        ]);

        let left = Paragraph::new(keys).style(Style::default().bg(Color::DarkGray));
        frame.render_widget(left, outer[3]);

        // Mode badge — right-aligned in the status bar
        let badge_width = mode_label.len() as u16;
        let badge_area = ratatui::layout::Rect {
            x: outer[3].right().saturating_sub(badge_width),
            y: outer[3].y,
            width: badge_width,
            height: 1,
        };
        let badge = Paragraph::new(mode_label).style(
            Style::default()
                .bg(mode_color)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        );
        frame.render_widget(badge, badge_area);
    }
}

fn key_hint<'a>(key: &'a str, label: &'a str) -> Span<'a> {
    // alternating key/label styling in the status bar
    Span::raw(format!("  [{}] {}  ", key, label))
}
