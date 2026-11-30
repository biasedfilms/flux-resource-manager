mod details;
mod processes;

use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear},
};

use crate::{
    app::{App, View},
    metrics::{Capacity, History},
    theme::Theme,
};

#[cfg(test)]
mod tests;

pub fn draw(frame: &mut Frame, app: &mut App, theme: &Theme) {
    let area = frame.area();
    frame
        .buffer_mut()
        .set_style(area, Style::new().bg(theme.base).fg(theme.text));
    if area.width < 40 || area.height < 12 {
        put(
            frame,
            area,
            0,
            Line::styled("Resize to at least 40x12", Style::new().fg(theme.warning)),
        );
        return;
    }

    let header_height = if area.width >= 76 && area.height >= 22 {
        4
    } else {
        2
    };
    header(frame, rows(area, 0, header_height), app, theme);
    let body = rows(area, header_height, area.height - header_height - 1);
    match app.view {
        View::Overview => overview(frame, body, app, theme),
        View::Processes => processes::draw(frame, body, app, theme),
        View::Cores => details::cores(frame, body, app, theme),
        View::Volumes => details::volumes(frame, body, app, theme),
        View::Interfaces => details::interfaces(frame, body, app, theme),
        View::System => details::system(frame, body, app, theme),
    }
    footer(frame, rows(area, area.height - 1, 1), app, theme);
    if app.help {
        help(frame, area, theme);
    }
}

fn header(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let version = env!("CARGO_PKG_VERSION");
    let hostname = app.sample.host.hostname.as_deref().unwrap_or("N/A");
    let os = app.sample.host.os.as_deref().unwrap_or("N/A");
    let arch = or_na(&app.sample.host.architecture);
    let (state, state_color) = if app.paused {
        ("PAUSED", theme.warning)
    } else if !app.ready {
        ("SAMPLING", theme.muted)
    } else {
        ("LIVE", theme.healthy)
    };
    let status = format!("{} {state}", theme.glyphs.fill);
    let brand = Style::new().fg(theme.brand).add_modifier(Modifier::BOLD);
    let muted = Style::new().fg(theme.muted);
    let status_style = Style::new().fg(state_color).add_modifier(Modifier::BOLD);
    if area.height == 4 {
        let wordmark = if theme.glyphs.ascii {
            ["### #   # # # #", "##  #   # #  # ", "#   ### ### # #"]
        } else {
            ["███ █   █ █ █ █", "█▀  █   █ █  █ ", "▀   ▀▀▀ ▀▀▀ █ █"]
        };
        let logo = cols(area, 1, 17);
        for (y, row) in wordmark.into_iter().enumerate() {
            put(frame, logo, y as u16, Line::styled(row, brand));
        }
        let meta = cols(area, 20, area.width - 21);
        put(
            frame,
            meta,
            0,
            Line::from(vec![
                Span::styled(format!("v{version}   "), brand),
                Span::styled("System monitoring, simplified.", muted),
            ]),
        );
        put(
            frame,
            meta,
            1,
            Line::styled(format!("{hostname}   {os} / {arch}"), muted),
        );
        put(
            frame,
            meta,
            2,
            Line::from(vec![
                Span::styled(status, status_style),
                Span::styled(
                    format!("   Up {}", uptime(app.sample.uptime_seconds)),
                    muted,
                ),
            ]),
        );
    } else {
        let left = cols(area, 1, area.width - 14);
        put(
            frame,
            left,
            0,
            Line::from(vec![
                Span::styled(format!("FLUX {version}  "), brand),
                Span::styled(os, muted),
            ]),
        );
        put(
            frame,
            cols(area, area.width - 12, 11),
            0,
            Line::styled(status, status_style).right_aligned(),
        );
    }

    let tabs = cols(area, 1, area.width - 2);
    let tab_style = |view| {
        if app.view == view {
            theme.selection()
        } else {
            muted
        }
    };
    let titles = if tabs.width >= 64 {
        View::ALL
            .into_iter()
            .flat_map(|view| {
                [
                    Span::styled(format!(" {} ", view.title()), tab_style(view)),
                    Span::raw(" "),
                ]
            })
            .collect()
    } else {
        vec![
            Span::styled(format!(" {} ", app.view.title()), tab_style(app.view)),
            Span::styled(
                format!("  {}/{}", app.view as usize + 1, View::ALL.len()),
                muted,
            ),
        ]
    };
    put(frame, tabs, area.height - 1, Line::from(titles));
}

fn overview(frame: &mut Frame, area: Rect, app: &mut App, theme: &Theme) {
    let full = area.width >= 68 && area.height >= 17;
    let side_by_side = area.width >= 58 && area.height >= 12;
    let primary_height = if full && area.height >= 24 {
        8
    } else if side_by_side {
        6
    } else {
        3
    };
    let secondary_height = if full && area.height >= 24 {
        8
    } else if full {
        6
    } else {
        0
    };
    let primary = rows(area, 0, primary_height);
    if side_by_side {
        let (left, right) = pair(primary);
        cpu(frame, left, app, theme);
        memory(frame, right, app, theme);
    } else {
        let inner = panel(frame, primary, "Resources", false, theme);
        let cpu = percentage(app.sample.cpu);
        let memory = percentage(app.sample.memory.map(Capacity::percent));
        put(
            frame,
            inner,
            0,
            Line::from(vec![
                Span::styled(format!("CPU {cpu}   "), Style::new().fg(theme.cpu)),
                Span::styled(format!("RAM {memory}"), Style::new().fg(theme.memory)),
            ]),
        );
    }
    if full {
        let (left, right) = pair(rows(area, primary_height, secondary_height));
        storage(frame, left, app, theme);
        network(frame, right, app, theme);
    }
    let top = primary_height + secondary_height;
    processes::draw(frame, rows(area, top, area.height - top), app, theme);
}

fn cpu(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let inner = panel(frame, area, "CPU", false, theme);
    let model = app.sample.host.cpu_model.as_deref().unwrap_or("N/A");
    let count = count_label(app.sample.cores.len());
    put(
        frame,
        inner,
        0,
        Line::styled(
            format!("{model} / {count} logical"),
            Style::new().fg(theme.muted),
        ),
    );
    gauge(frame, inner, 1, "Load", app.sample.cpu, theme.cpu, theme);
    spark(frame, inner, 2, &app.history.cpu, 100.0, theme.cpu, theme);
    if inner.height >= 4 {
        put(
            frame,
            inner,
            3,
            Line::from(vec![
                Span::styled("Cores  ", Style::new().fg(theme.muted)),
                Span::styled(
                    levels(
                        app.sample.cores.iter().map(|entry| entry.map(f64::from)),
                        100.0,
                        theme,
                    ),
                    Style::new().fg(theme.cpu),
                ),
            ]),
        );
    }
    if inner.height >= 5 {
        history_caption(frame, inner, 4, app.history.cpu.values.len(), theme);
    }
}

fn memory(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let inner = panel(frame, area, "Memory", false, theme);
    let ram = app.sample.memory;
    let (used, total, available) = ram.map_or(("N/A".into(), "N/A".into(), "N/A".into()), |ram| {
        (bytes(ram.used()), bytes(ram.total), bytes(ram.available))
    });
    put(
        frame,
        inner,
        0,
        Line::styled(
            format!("{used} / {total} used"),
            Style::new().fg(theme.memory),
        ),
    );
    gauge(
        frame,
        inner,
        1,
        "RAM",
        ram.map(Capacity::percent),
        theme.memory,
        theme,
    );
    spark(
        frame,
        inner,
        2,
        &app.history.memory,
        100.0,
        theme.memory,
        theme,
    );
    if inner.height >= 5 {
        put(
            frame,
            inner,
            3,
            Line::styled(
                format!("{available} available"),
                Style::new().fg(theme.muted),
            ),
        );
    }
    let swap = capacity_text(app.sample.swap);
    let y = if inner.height >= 5 { 4 } else { 3 };
    put(
        frame,
        inner,
        y,
        Line::styled(format!("Swap  {swap}"), Style::new().fg(theme.swap)),
    );
}

fn storage(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let inner = panel(frame, area, "Storage", false, theme);
    if app.sample.volumes.is_empty() {
        put(
            frame,
            inner,
            0,
            Line::styled("No volumes reported", Style::new().fg(theme.muted)),
        );
        return;
    }
    let stacked = inner.width >= 40 && inner.height >= 5;
    let label_width = if stacked {
        inner.width
    } else {
        inner.width.saturating_sub(24)
    };
    let stride = if stacked { 2 } else { 1 };
    let visible = usize::from(inner.height.saturating_sub(1) / stride);
    for (index, volume) in app.sample.volumes.iter().take(visible).enumerate() {
        let y = index as u16 * stride;
        let title = if stacked {
            format!("{}  {}", volume.name, volume.mount)
        } else {
            volume.mount.clone()
        };
        put(frame, cols(inner, 0, label_width), y, Line::raw(title));
        let usage = volume.capacity.map(Capacity::percent);
        let value = volume.capacity.map_or_else(
            || "N/A".into(),
            |cap| format!("{}  {} free", percentage(usage), bytes(cap.available)),
        );
        let split = if stacked {
            inner.width.saturating_sub(value.len() as u16 + 3)
        } else {
            label_width
        };
        let stats_y = y + u16::from(stacked);
        put(
            frame,
            cols(inner, split, inner.width - split),
            stats_y,
            Line::styled(value, Style::new().fg(theme.storage)).right_aligned(),
        );
        if stacked {
            put(
                frame,
                inner,
                stats_y,
                bar(usage, split, theme.storage, theme),
            );
        }
    }
    let remaining = app.sample.volumes.len().saturating_sub(visible);
    let note = if remaining > 0 {
        format!("+{remaining} in Volumes")
    } else {
        "Capacity per mount".into()
    };
    put(
        frame,
        inner,
        inner.height.saturating_sub(1),
        Line::styled(note, Style::new().fg(theme.muted)),
    );
}

fn network(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let inner = panel(frame, area, "Network", false, theme);
    let network = &app.sample.network;
    if network.interfaces.is_empty() {
        put(
            frame,
            inner,
            0,
            Line::styled("No interfaces reported", Style::new().fg(theme.muted)),
        );
        return;
    }
    let peak = traffic_graph(frame, inner, app, theme);
    put(
        frame,
        inner,
        2,
        Line::styled(
            format!(
                "{} interfaces / {} in / {} out",
                network.interfaces.len(),
                bytes(network.received),
                bytes(network.sent)
            ),
            Style::new().fg(theme.muted),
        ),
    );
    if inner.height >= 5 {
        put(
            frame,
            inner,
            4,
            Line::styled(
                format!("History scale  {}", rate(Some(peak))),
                Style::new().fg(theme.muted),
            ),
        );
    }
}

fn traffic_graph(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> f64 {
    let chart = cols(area, 20, area.width.saturating_sub(20));
    let peak = rate_peak(&app.history.received, chart.width)
        .max(rate_peak(&app.history.sent, chart.width))
        .max(1.0);
    for (y, title, value, color, history) in [
        (
            0,
            "Down",
            app.sample.network.received_rate,
            theme.download,
            &app.history.received,
        ),
        (
            1,
            "Up",
            app.sample.network.sent_rate,
            theme.upload,
            &app.history.sent,
        ),
    ] {
        put(
            frame,
            cols(area, 0, 19),
            y,
            Line::styled(
                format!("{title:<5} {}", rate(value)),
                Style::new().fg(color),
            ),
        );
        spark(frame, chart, y, history, peak, color, theme);
    }
    peak
}

fn footer(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    frame
        .buffer_mut()
        .set_style(area, Style::new().bg(theme.overlay));
    let keys = if app.help {
        "Esc close  q quit"
    } else if app.searching() {
        "Enter apply  Esc cancel  Ctrl+U clear"
    } else if area.width < 57 {
        "Tab views  / find  p pause  ? keys"
    } else if app.view.has_processes() {
        "Tab views  / find  s sort  r reverse  p pause  ? keys  q quit"
    } else {
        "Tab views  j/k scroll  / find  p pause  ? keys  q quit"
    };
    let style = Style::new().fg(theme.muted);
    put(
        frame,
        cols(area, 1, area.width - 2),
        0,
        Line::styled(keys, style),
    );
    if area.width >= 92 {
        put(
            frame,
            cols(area, area.width - 28, 27),
            0,
            Line::styled("Created by Mikael Kalesaran", style).right_aligned(),
        );
    }
}

fn help(frame: &mut Frame, area: Rect, theme: &Theme) {
    let width = area.width.saturating_sub(2).min(57);
    let height = area.height.min(14);
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, popup);
    let block = Block::bordered()
        .border_set(theme.glyphs.border)
        .title(" Keyboard shortcuts ")
        .border_style(Style::new().fg(theme.active))
        .style(Style::new().bg(theme.overlay).fg(theme.text));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    let keys = [
        ("q / Ctrl+C", "Quit"),
        ("Esc / ?", "Close this reference"),
        ("Tab / Shift+Tab", "Next / prior view"),
        ("Arrows / j / k", "Move or scroll"),
        ("Page Up / Down", "Move one page"),
        ("/", "Find name or PID"),
        ("Enter / Esc", "Apply / cancel search"),
        ("Ctrl+U / Esc", "Clear filter"),
        ("s / r", "Sort / reverse"),
        ("p", "Pause / resume"),
    ];
    for (y, (key, help)) in keys.into_iter().enumerate() {
        let key_width = if inner.width < 44 { 17 } else { 19 };
        put(
            frame,
            inner,
            y as u16,
            Line::from(vec![
                Span::styled(format!("{key:<key_width$}"), Style::new().fg(theme.active)),
                Span::raw(help),
            ]),
        );
    }
    put(
        frame,
        inner,
        11,
        Line::styled(" Created by Mikael Kalesaran", Style::new().fg(theme.muted)),
    );
}

fn panel(frame: &mut Frame, area: Rect, title: &str, active: bool, theme: &Theme) -> Rect {
    let border = if active { theme.active } else { theme.border };
    let block = Block::new()
        .borders(Borders::ALL)
        .border_set(theme.glyphs.border)
        .border_style(Style::new().fg(border))
        .title(Line::styled(
            format!(" {title} "),
            Style::new()
                .fg(if active { theme.active } else { theme.text })
                .add_modifier(Modifier::BOLD),
        ))
        .style(Style::new().bg(theme.panel).fg(theme.text));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    cols(inner, 1, inner.width.saturating_sub(2))
}

fn gauge(
    frame: &mut Frame,
    area: Rect,
    y: u16,
    label: &str,
    value: Option<f32>,
    color: Color,
    theme: &Theme,
) {
    if y >= area.height {
        return;
    }
    let value_text = percentage(value);
    let gauge_start = label.len() as u16 + 2;
    let width = area
        .width
        .saturating_sub(gauge_start + value_text.len() as u16 + 2);
    put(
        frame,
        cols(area, 0, gauge_start),
        y,
        Line::styled(label, Style::new().fg(theme.muted)),
    );
    put(
        frame,
        cols(area, gauge_start, width),
        y,
        bar(value, width, color, theme),
    );
    let value_color = match value {
        Some(value) if value >= 95.0 => theme.critical,
        Some(value) if value >= 85.0 => theme.warning,
        _ => color,
    };
    put(
        frame,
        cols(
            area,
            gauge_start + width,
            area.width.saturating_sub(gauge_start + width),
        ),
        y,
        Line::styled(value_text, Style::new().fg(value_color)).right_aligned(),
    );
}

fn bar(value: Option<f32>, width: u16, color: Color, theme: &Theme) -> Line<'static> {
    let width = usize::from(width);
    let count = value.map_or(0, |value| {
        (f32::clamp(value, 0.0, 100.0) / 100.0 * width as f32).round() as usize
    });
    Line::from(vec![
        Span::styled(
            theme.glyphs.fill.to_string().repeat(count),
            Style::new().fg(color),
        ),
        Span::styled(
            theme.glyphs.empty.to_string().repeat(width - count),
            theme.empty(),
        ),
    ])
}

fn levels(values: impl IntoIterator<Item = Option<f64>>, max: f64, theme: &Theme) -> String {
    values
        .into_iter()
        .map(|value| match value {
            None => ' ',
            Some(value) if value <= 0.0 => theme.glyphs.empty,
            Some(value) => {
                let step = (value / max * 8.0).ceil().clamp(1.0, 8.0) as usize;
                theme.glyphs.levels[step - 1]
            }
        })
        .collect()
}

fn spark<T: Copy + Into<f64>>(
    frame: &mut Frame,
    area: Rect,
    y: u16,
    history: &History<T>,
    max: f64,
    color: Color,
    theme: &Theme,
) {
    if y >= area.height || area.width == 0 {
        return;
    }
    let pad = usize::from(area.width).saturating_sub(history.values.len());
    let skip = history.values.len().saturating_sub(usize::from(area.width));
    let points = levels(
        history
            .values
            .iter()
            .skip(skip)
            .map(|option| option.map(Into::into)),
        max,
        theme,
    );
    put(
        frame,
        area,
        y,
        Line::from(vec![
            Span::styled(theme.glyphs.empty.to_string().repeat(pad), theme.empty()),
            Span::styled(points, Style::new().fg(color)),
        ]),
    );
}

fn rate_peak(history: &History<f64>, width: u16) -> f64 {
    history
        .values
        .iter()
        .rev()
        .take(usize::from(width))
        .flatten()
        .copied()
        .fold(0.0, f64::max)
}

fn history_caption(frame: &mut Frame, area: Rect, y: u16, count: usize, theme: &Theme) {
    let count = count.min(usize::from(area.width));
    let tail = if count == 1 { "sample" } else { "samples" };
    put(
        frame,
        area,
        y,
        Line::styled(format!("Last {count} {tail}"), Style::new().fg(theme.muted)),
    );
}

fn put(frame: &mut Frame, area: Rect, y: u16, line: Line<'_>) {
    if y >= area.height || area.width == 0 {
        return;
    }
    let x = if line.alignment == Some(Alignment::Right) {
        area.x
            + area
                .width
                .saturating_sub(u16::try_from(line.width()).unwrap_or(u16::MAX))
    } else {
        area.x
    };
    frame
        .buffer_mut()
        .set_line(x, area.y + y, &line, area.right() - x);
}

fn pair(area: Rect) -> (Rect, Rect) {
    let left = (area.width - 1) / 2;
    (
        cols(area, 0, left),
        cols(area, left + 1, area.width - left - 1),
    )
}

fn rows(area: Rect, offset: u16, height: u16) -> Rect {
    Rect::new(
        area.x,
        area.y + offset.min(area.height),
        area.width,
        height.min(area.height.saturating_sub(offset)),
    )
}

fn cols(area: Rect, offset: u16, width: u16) -> Rect {
    Rect::new(
        area.x + offset.min(area.width),
        area.y,
        width.min(area.width.saturating_sub(offset)),
        area.height,
    )
}

fn percentage(value: Option<f32>) -> String {
    value.map_or_else(|| "N/A".into(), |value| format!("{value:.1}%"))
}

fn bytes(value: u64) -> String {
    units(value as f64)
}

fn units(mut value: f64) -> String {
    const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let mut index = 0;
    while value >= 1024.0 && index < UNITS.len() - 1 {
        value /= 1024.0;
        index += 1;
    }
    if index == 0 && (value.fract() == 0.0 || value >= 10.0) {
        format!("{value:.0} {}", UNITS[index])
    } else {
        format!("{value:.1} {}", UNITS[index])
    }
}

fn rate(value: Option<f64>) -> String {
    value.map_or_else(|| "N/A".into(), |value| format!("{}/s", units(value)))
}

fn capacity_text(capacity: Option<Capacity>) -> String {
    capacity.map_or_else(
        || "N/A".into(),
        |cap| format!("{} / {} used", bytes(cap.used()), bytes(cap.total)),
    )
}

fn uptime(seconds: Option<u64>) -> String {
    seconds.map_or_else(
        || "N/A".into(),
        |s| {
            let minutes = s / 60;
            let days = minutes / 1440;
            let hours = minutes / 60 % 24;
            let mins = minutes % 60;
            if days > 0 {
                format!("{days}d {hours}h {mins}m")
            } else if hours > 0 {
                format!("{hours}h {mins}m")
            } else {
                format!("{mins}m")
            }
        },
    )
}

fn count_label(count: usize) -> String {
    if count == 0 {
        "N/A".into()
    } else {
        count.to_string()
    }
}

fn or_na(text: &str) -> &str {
    if text.is_empty() { "N/A" } else { text }
}
