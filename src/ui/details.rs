use super::*;

pub fn cores(frame: &mut Frame, area: Rect, app: &mut App, theme: &Theme) {
    let inner = panel(frame, area, "Cores", true, theme);
    let chart = cols(inner, 0, inner.width.min(80));
    let model = app.sample.host.cpu_model.as_deref().unwrap_or("N/A");
    put(
        frame,
        inner,
        0,
        Line::raw(format!(
            "{model} / {} logical cores",
            count_label(app.sample.cores.len())
        )),
    );
    gauge(frame, chart, 1, "Total", app.sample.cpu, theme.cpu, theme);
    spark(frame, chart, 2, &app.history.cpu, 100.0, theme.cpu, theme);
    let page = inner.height.saturating_sub(4) as usize;
    app.fit_detail(app.sample.cores.len(), page);
    let cores = &app.sample.cores;
    page_caption(frame, inner, 3, app, page, "logical cores", theme);
    for (y, (index, usage)) in cores
        .iter()
        .enumerate()
        .skip(app.detail_offset)
        .take(page)
        .enumerate()
    {
        gauge(
            frame,
            chart,
            y as u16 + 4,
            &format!("Core {index:03}"),
            *usage,
            theme.cpu,
            theme,
        );
    }
}

pub fn volumes(frame: &mut Frame, area: Rect, app: &mut App, theme: &Theme) {
    let inner = panel(frame, area, "Volumes", true, theme);
    let wide = inner.width >= 90;
    let stride = if wide { 1 } else { 4 };
    let page = (inner.height.saturating_sub(2) / stride) as usize;
    let muted = Style::new().fg(theme.muted);
    app.fit_detail(app.sample.volumes.len(), page);
    page_caption(frame, inner, 0, app, page, "mounted volumes", theme);
    let stats_width = 42;
    let labels_width = inner.width.saturating_sub(stats_width);
    put(
        frame,
        inner,
        1,
        Line::styled("Capacity shown per mount", muted),
    );
    if wide {
        put(
            frame,
            cols(inner, labels_width, stats_width),
            1,
            Line::styled(
                format!(
                    "{:>6}  {:>9}  {:>9}  {:>9}",
                    "Used %", "Used", "Available", "Total"
                ),
                muted,
            ),
        );
    }
    let start = app.detail_offset;
    for (index, volume) in app.sample.volumes.iter().skip(start).take(page).enumerate() {
        let y = index as u16 * stride + 2;
        let name = if volume.removable {
            format!("{} [removable]", volume.name)
        } else {
            volume.name.clone()
        };
        let (used, free, total, percent) = volume.capacity.map_or_else(
            || ("N/A".into(), "N/A".into(), "N/A".into(), "N/A".into()),
            |cap| {
                (
                    bytes(cap.used()),
                    bytes(cap.available),
                    bytes(cap.total),
                    percentage(Some(cap.percent())),
                )
            },
        );
        let value = Style::new().fg(theme.storage);
        if wide {
            let label_width = labels_width / 2;
            let second = labels_width - label_width;
            put(
                frame,
                cols(inner, 0, label_width.saturating_sub(1)),
                y,
                Line::raw(name),
            );
            put(
                frame,
                cols(inner, label_width, second.saturating_sub(1)),
                y,
                Line::styled(&volume.mount, muted),
            );
            put(
                frame,
                cols(inner, labels_width, stats_width),
                y,
                Line::styled(
                    format!("{percent:>6}  {used:>9}  {free:>9}  {total:>9}"),
                    value,
                ),
            );
        } else {
            put(frame, inner, y, Line::raw(name));
            put(frame, inner, y + 1, Line::styled(&volume.mount, muted));
            put(
                frame,
                inner,
                y + 2,
                Line::styled(format!("{percent}  {used} used"), value),
            );
            put(
                frame,
                inner,
                y + 3,
                Line::styled(format!("{free} free / {total} total"), value),
            );
        }
    }
}

pub fn interfaces(frame: &mut Frame, area: Rect, app: &mut App, theme: &Theme) {
    let inner = panel(frame, area, "Interfaces", true, theme);
    let network_style = Style::new().fg(theme.muted);
    let wide = inner.width >= 73;
    let stride = if wide { 1 } else { 3 };
    let page = (inner.height.saturating_sub(4) / stride) as usize;
    app.fit_detail(app.sample.network.interfaces.len(), page);
    let network = &app.sample.network;
    if !network.interfaces.is_empty() {
        traffic_graph(frame, inner, app, theme);
        put(
            frame,
            inner,
            2,
            Line::styled(
                format!(
                    "{} received / {} sent",
                    bytes(network.received),
                    bytes(network.sent)
                ),
                network_style,
            ),
        );
    }
    page_caption(frame, inner, 3, app, page, "interfaces", theme);
    for (index, interface) in network
        .interfaces
        .iter()
        .skip(app.detail_offset)
        .take(page)
        .enumerate()
    {
        let y = index as u16 * stride + 4;
        let received = format!(
            "Down {}  {} total",
            rate(interface.received_rate),
            bytes(interface.received)
        );
        let sent = format!(
            "Up {}  {} total",
            rate(interface.sent_rate),
            bytes(interface.sent)
        );
        let down = Style::new().fg(theme.download);
        let up = Style::new().fg(theme.upload);
        if wide {
            let width = inner.width - 60;
            put(
                frame,
                cols(inner, 0, width - 1),
                y,
                Line::raw(&interface.name),
            );
            put(
                frame,
                cols(inner, width, 31),
                y,
                Line::styled(received, down),
            );
            put(
                frame,
                cols(inner, width + 32, 28),
                y,
                Line::styled(sent, up),
            );
        } else {
            put(frame, inner, y, Line::raw(&interface.name));
            put(frame, inner, y + 1, Line::styled(received, down));
            put(frame, inner, y + 2, Line::styled(sent, up));
        }
    }
}

pub fn system(frame: &mut Frame, area: Rect, app: &mut App, theme: &Theme) {
    let inner = panel(frame, area, "System", true, theme);
    let host = app.sample.host.clone();
    let up = uptime(app.sample.uptime_seconds);
    let physical = count_label(host.physical_cores.unwrap_or_default());
    let logical = count_label(app.sample.cores.len());
    let ram = app.sample.memory;
    let usage = ram.map_or_else(
        || "N/A".into(),
        |ram| format!("{} of {}", bytes(ram.used()), bytes(ram.total)),
    );
    let available = ram.map_or_else(|| "N/A".into(), |ram| bytes(ram.available));
    let swap = capacity_text(app.sample.swap);
    let lines = [
        ("Host", host.hostname.as_deref().unwrap_or("N/A")),
        ("OS", host.os.as_deref().unwrap_or("N/A")),
        ("Architecture", or_na(&host.architecture)),
        ("Kernel", host.kernel.as_deref().unwrap_or("N/A")),
        ("Uptime", &up),
        ("CPU", host.cpu_model.as_deref().unwrap_or("N/A")),
        ("Logical cores", &logical),
        ("Physical cores", &physical),
        ("RAM used", &usage),
        ("RAM available", &available),
        ("Swap", &swap),
        ("", ""),
        ("", "Created by Mikael Kalesaran"),
    ];
    let page = inner.height as usize;
    app.fit_detail(lines.len(), page);
    for (index, (label, value)) in lines
        .into_iter()
        .skip(app.detail_offset)
        .take(page)
        .enumerate()
    {
        let label = if label.is_empty() {
            String::new()
        } else {
            format!("{label:<16}")
        };
        put(
            frame,
            inner,
            index as u16,
            Line::from(vec![
                Span::styled(label, Style::new().fg(theme.muted)),
                Span::raw(value),
            ]),
        );
    }
}

fn page_caption(
    frame: &mut Frame,
    area: Rect,
    y: u16,
    app: &App,
    page: usize,
    kind: &str,
    theme: &Theme,
) {
    let end = (app.detail_offset + page).min(app.detail_count);
    let text = if end == 0 {
        format!("No {kind} reported")
    } else {
        format!(
            "{}-{end} / {} {kind}",
            app.detail_offset + 1,
            app.detail_count
        )
    };
    put(
        frame,
        area,
        y,
        Line::styled(text, Style::new().fg(theme.muted)),
    );
}
