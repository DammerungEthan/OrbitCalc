//! Number and duration formatting.

/// About seven significant digits, in scientific notation when very large or
/// very small.
pub fn format_number(x: f64) -> String {
    if x == 0.0 {
        "0".into()
    } else if x.is_infinite() {
        if x > 0.0 { "∞" } else { "−∞" }.into()
    } else if x.abs() >= 1e9 || x.abs() < 1e-3 {
        format!("{x:.6e}")
    } else {
        let decimals = (6.0 - x.abs().log10().floor()).clamp(0.0, 9.0) as usize;
        format!("{x:.decimals$}")
    }
}

/// `1 d 02 h 03 min 04 s` style duration.
pub fn format_duration(seconds: f64) -> String {
    let sign = if seconds < 0.0 { "−" } else { "" };
    let s = seconds.abs();
    if s < 60.0 {
        return format!("{sign}{s:.3} s");
    }
    if s >= 86_400.0 * 1e4 {
        return format!("{sign}{:.4e} d", s / 86_400.0);
    }
    let total = s.round() as u64;
    let (d, h, m, s) = (
        total / 86_400,
        total / 3600 % 24,
        total / 60 % 60,
        total % 60,
    );
    if d > 0 {
        format!("{sign}{d} d {h:02} h {m:02} min {s:02} s")
    } else {
        format!("{sign}{h} h {m:02} min {s:02} s")
    }
}

/// Text of a value in an input box: up to `decimals`, no trailing zeros.
pub(super) fn input_text(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    // Keep tiny non-zero values from reading as zero.
    if value != 0.0 && (value.abs() < 1e-6 || value.abs() >= 1e15) {
        format!("{value:e}")
    } else {
        text.into()
    }
}
