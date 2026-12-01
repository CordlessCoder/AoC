//! Horizontal dot plots as self-contained SVG: one row per entry, a dot at the estimate and a
//! line across its interval. The SVG carries its own surface, so it reads on light and dark
//! pages alike, and switches to dark colours when the viewer's system is dark.

use std::fmt::Write;

use aoc_harness::runner::Ns;

pub struct Row {
    pub label: String,
    pub value_ns: f64,
    pub low_ns: f64,
    pub high_ns: f64,
}

pub struct DotPlot<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
    /// What the interval is, for the description, e.g. `interquartile range`.
    pub interval: &'a str,
    pub rows: &'a [Row],
    /// A closing line, e.g. which entries are not shown and why.
    pub footnote: Option<&'a str>,
}

const WIDTH: f64 = 760.0;
const LABEL_WIDTH: f64 = 190.0;
const VALUE_WIDTH: f64 = 96.0;
const ROW_HEIGHT: f64 = 26.0;
const TOP: f64 = 70.0;
const PLOT_LEFT: f64 = 16.0 + LABEL_WIDTH;
const PLOT_RIGHT: f64 = WIDTH - 16.0 - VALUE_WIDTH;

const STYLE: &str = "
.surface { fill: #ffffff; }
.title { fill: #191919; font-size: 15px; font-weight: 600; }
.subtitle, .value, .tick, .note { fill: #666666; font-size: 12px; }
.label { fill: #191919; font-size: 13px; }
.grid { stroke: #e6e6e6; stroke-width: 1; }
.interval { stroke: #257de0; stroke-opacity: 0.45; stroke-width: 2; stroke-linecap: round; }
.dot { fill: #257de0; stroke: #ffffff; stroke-width: 2; }
text { font-family: system-ui, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif; }
.value, .tick { font-variant-numeric: tabular-nums; }
@media (prefers-color-scheme: dark) {
  .surface { fill: #191919; }
  .title, .label { fill: #efefef; }
  .subtitle, .value, .tick, .note { fill: #9c9c9c; }
  .grid { stroke: #333333; }
  .interval { stroke: #338ced; }
  .dot { fill: #338ced; stroke: #191919; }
}
";

/// Linear from zero when the values span less than this ratio, log10 otherwise.
const LOG_RATIO: f64 = 20.0;

enum Scale {
    Linear { max: f64 },
    Log { min: f64, max: f64 },
}

impl Scale {
    fn fit(rows: &[Row]) -> Self {
        let low = rows
            .iter()
            .map(|r| r.low_ns.min(r.value_ns))
            .fold(f64::INFINITY, f64::min);
        let high = rows
            .iter()
            .map(|r| r.high_ns.max(r.value_ns))
            .fold(0.0, f64::max);
        if low > 0.0 && high / low > LOG_RATIO {
            Self::Log {
                min: 10f64.powf(low.log10().floor()),
                max: 10f64.powf(high.log10().ceil()),
            }
        } else {
            Self::Linear {
                max: nice_ceiling(high.max(1.0)),
            }
        }
    }

    fn x(&self, ns: f64) -> f64 {
        let fraction = match *self {
            Self::Linear { max } => ns / max,
            Self::Log { min, max } => {
                (ns.max(min).log10() - min.log10()) / (max.log10() - min.log10())
            }
        };
        PLOT_LEFT + fraction.clamp(0.0, 1.0) * (PLOT_RIGHT - PLOT_LEFT)
    }

    fn ticks(&self) -> Vec<f64> {
        match *self {
            Self::Linear { max } => {
                let step = max / 5.0;
                (0..=5).map(|i| step * f64::from(i)).collect()
            }
            Self::Log { min, max } => {
                let mut ticks = vec![min];
                while *ticks.last().expect("non-empty") < max * 0.999 {
                    let next = ticks.last().expect("non-empty") * 10.0;
                    ticks.push(next);
                }
                ticks
            }
        }
    }

    fn describe(&self) -> &'static str {
        match self {
            Self::Linear { .. } => "linear axis from zero",
            Self::Log { .. } => "logarithmic axis",
        }
    }
}

/// The smallest of 1, 2 or 5 times a power of ten that is at least `value`.
fn nice_ceiling(value: f64) -> f64 {
    let power = 10f64.powf(value.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|step| step * power)
        .find(|&candidate| candidate >= value * 0.999_999)
        .expect("10 × power covers value")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Short tick labels: `10 µs`, `1 ms`.
fn tick_label(ns: f64) -> String {
    if ns == 0.0 {
        return "0".into();
    }
    let (value, unit) = match ns {
        ns if ns >= 1e9 => (ns / 1e9, "s"),
        ns if ns >= 1e6 => (ns / 1e6, "ms"),
        ns if ns >= 1e3 => (ns / 1e3, "µs"),
        ns => (ns, "ns"),
    };
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{text} {unit}")
}

pub fn render(plot: &DotPlot) -> String {
    let scale = Scale::fit(plot.rows);
    let rows_height = ROW_HEIGHT * plot.rows.len() as f64;
    let axis_y = TOP + rows_height + 6.0;
    let footnote_height = if plot.footnote.is_some() { 22.0 } else { 0.0 };
    let height = axis_y + 34.0 + footnote_height;

    let description = format!(
        "{}. Dots mark each entry's time and lines its {}, on a {}. {}",
        plot.subtitle,
        plot.interval,
        scale.describe(),
        plot.rows
            .iter()
            .map(|r| format!("{}: {}", r.label, Ns(r.value_ns)))
            .collect::<Vec<_>>()
            .join("; "),
    );

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" role="img" aria-labelledby="title desc">
<title id="title">{}</title>
<desc id="desc">{}</desc>
<style>{STYLE}</style>
<rect class="surface" width="{WIDTH}" height="{height}" rx="8"/>
<text class="title" x="16" y="28">{}</text>
<text class="subtitle" x="16" y="48">{}</text>
"#,
        escape(plot.title),
        escape(&description),
        escape(plot.title),
        escape(plot.subtitle),
    );

    for tick in scale.ticks() {
        let x = scale.x(tick);
        let _ = writeln!(
            svg,
            r#"<line class="grid" x1="{x:.1}" y1="{:.1}" x2="{x:.1}" y2="{axis_y:.1}"/>"#,
            TOP - 6.0
        );
        let _ = writeln!(
            svg,
            r#"<text class="tick" x="{x:.1}" y="{:.1}" text-anchor="middle">{}</text>"#,
            axis_y + 16.0,
            escape(&tick_label(tick))
        );
    }

    for (index, row) in plot.rows.iter().enumerate() {
        let y = TOP + ROW_HEIGHT * index as f64 + ROW_HEIGHT / 2.0;
        let (low, high, at) = (
            scale.x(row.low_ns),
            scale.x(row.high_ns),
            scale.x(row.value_ns),
        );
        let _ = writeln!(
            svg,
            r#"<text class="label" x="16" y="{:.1}">{}</text>"#,
            y + 4.5,
            escape(&row.label)
        );
        if high - low >= 1.0 {
            let _ = writeln!(
                svg,
                r#"<line class="interval" x1="{low:.1}" y1="{y:.1}" x2="{high:.1}" y2="{y:.1}"/>"#
            );
        }
        let _ = writeln!(
            svg,
            r#"<circle class="dot" cx="{at:.1}" cy="{y:.1}" r="5"/>"#
        );
        let _ = writeln!(
            svg,
            r#"<text class="value" x="{:.1}" y="{:.1}" text-anchor="end">{}</text>"#,
            WIDTH - 16.0,
            y + 4.5,
            escape(&Ns(row.value_ns).to_string())
        );
    }

    if let Some(note) = plot.footnote {
        let _ = writeln!(
            svg,
            r#"<text class="note" x="16" y="{:.1}">{}</text>"#,
            axis_y + 40.0,
            escape(note)
        );
    }
    svg.push_str("</svg>\n");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(label: &str, ns: f64) -> Row {
        Row {
            label: label.into(),
            value_ns: ns,
            low_ns: ns * 0.9,
            high_ns: ns * 1.1,
        }
    }

    #[test]
    fn wide_spans_get_a_log_axis() {
        let rows = [row("fast", 20.0), row("slow", 500_000.0)];
        assert!(matches!(Scale::fit(&rows), Scale::Log { .. }));
        let rows = [row("a", 7_000.0), row("b", 9_000.0)];
        assert!(matches!(Scale::fit(&rows), Scale::Linear { .. }));
    }

    #[test]
    fn values_and_labels_are_in_the_svg() {
        let rows = [row("rust-naive", 7_520.0), row("c <clang>", 7_340.0)];
        let svg = render(&DotPlot {
            title: "t",
            subtitle: "s",
            interval: "interquartile range",
            rows: &rows,
            footnote: Some("Not shown: x"),
        });
        assert!(svg.contains(">7.52 µs<"));
        assert!(svg.contains("c &lt;clang&gt;"));
        assert!(svg.contains("Not shown: x"));
    }

    #[test]
    fn nice_ceilings() {
        assert_eq!(nice_ceiling(7.3), 10.0);
        assert_eq!(nice_ceiling(180.0), 200.0);
        assert_eq!(nice_ceiling(400.0), 500.0);
        assert_eq!(nice_ceiling(1000.0), 1000.0);
    }
}
