use unicode_width::UnicodeWidthStr;

use super::*;
use crate::cli::Sort;

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App, theme: &Theme) {
    let inner = panel(frame, area, "Processes", true, theme);
    let muted = Style::new().fg(theme.muted);
    let active = Style::new().fg(theme.active).add_modifier(Modifier::BOLD);
    let page = inner.height.saturating_sub(2) as usize;
    app.fit_selection(page);

    let arrow = if app.descending {
        theme.glyphs.descending
    } else {
        theme.glyphs.ascending
    };
    if app.searching() {
        let prefix = "Find / ";
        let limit = usize::from(inner.width).saturating_sub(prefix.len() + 1);
        let query = tail(app.query(), limit);
        put(
            frame,
            inner,
            0,
            Line::from(vec![Span::styled(prefix, active), Span::raw(query)]),
        );
        if !app.help && inner.height > 0 {
            frame.set_cursor_position((inner.x + (prefix.len() + query.width()) as u16, inner.y));
        }
    } else {
        let end = (app.process_offset + page).min(app.visible.len());
        let count = if end > 0 {
            format!("{}-{end} / {}", app.process_offset + 1, app.visible.len())
        } else {
            format!("{} processes", app.visible.len())
        };
        let caption = format!("{count}  {} {arrow}", app.sort.label());
        put(
            frame,
            inner,
            0,
            Line::styled(&caption, muted).right_aligned(),
        );
        if !app.query().is_empty() {
            let max = inner.width.saturating_sub(caption.len() as u16 + 2);
            put(
                frame,
                cols(inner, 0, max),
                0,
                Line::styled(format!("/ {}", app.query()), active),
            );
        }
    }

    let pid_width = 9;
    let cpu_width = 9;
    let memory_width = 11;
    let status_width = if inner.width >= 60 { 13 } else { 0 };
    let name_width = inner
        .width
        .saturating_sub(pid_width + cpu_width + memory_width + status_width);
    let pid = cols(inner, 0, pid_width - 1);
    let name = cols(inner, pid_width, name_width.saturating_sub(1));
    let cpu = cols(inner, pid_width + name_width, cpu_width - 1);
    let memory = cols(inner, pid_width + name_width + cpu_width, memory_width - 1);
    let status = cols(
        inner,
        pid_width + name_width + cpu_width + memory_width + 1,
        status_width.saturating_sub(1),
    );
    let heading = |column| {
        if app.sort == column {
            active
        } else {
            muted.add_modifier(Modifier::BOLD)
        }
    };
    for (rect, column) in [
        (pid, Sort::Pid),
        (name, Sort::Name),
        (cpu, Sort::Cpu),
        (memory, Sort::Memory),
    ] {
        let text = Line::styled(column.label(), heading(column));
        put(
            frame,
            rect,
            1,
            if column == Sort::Name {
                text
            } else {
                text.right_aligned()
            },
        );
    }
    put(
        frame,
        status,
        1,
        Line::styled("Status", muted.add_modifier(Modifier::BOLD)),
    );

    if app.visible.is_empty() {
        let message = if !app.query().is_empty() {
            "No matching processes"
        } else if app.ready {
            "No processes reported"
        } else {
            "Waiting for first sample"
        };
        put(frame, inner, 2, Line::styled(message, muted));
    }
    let selected_pid = app.selected_pid();
    for (y, &index) in app
        .visible
        .iter()
        .skip(app.process_offset)
        .take(page)
        .enumerate()
    {
        let row = &app.sample.processes[index];
        let y = y as u16 + 2;
        let selected = Some(row.pid) == selected_pid;
        if selected {
            frame
                .buffer_mut()
                .set_style(rows(inner, y, 1), theme.selection());
            put(
                frame,
                cols(inner, 0, 1),
                y,
                Line::styled(
                    theme.glyphs.selection.to_string(),
                    Style::new().fg(theme.active),
                ),
            );
        }
        put(
            frame,
            pid,
            y,
            Line::raw(row.pid.to_string()).right_aligned(),
        );
        put(frame, name, y, Line::raw(&row.name));
        put(
            frame,
            cpu,
            y,
            Line::raw(percentage(row.cpu)).right_aligned(),
        );
        put(
            frame,
            memory,
            y,
            Line::raw(row.memory.map_or_else(|| "N/A".into(), bytes)).right_aligned(),
        );
        if status.width > 0 {
            put(frame, status, y, Line::raw(row.status.unwrap_or("N/A")));
        }
    }
}

fn tail(text: &str, limit: usize) -> &str {
    if text.width() <= limit {
        return text;
    }
    text.char_indices()
        .find_map(|(start, _)| {
            let suffix = &text[start..];
            (suffix.width() <= limit).then_some(suffix)
        })
        .unwrap_or_default()
}
