//! PH-S4B-U09 — детерминированное локале-зависимое форматирование значений.
//!
//! Чистые функции: только целочисленные входы, без float, wall-clock, RNG и `Intl`.
//! Provenance (`txid`, `round`, `anchor_id`, метрики) не форматируется и не переводится.
//! Зеркальный JS-форматтер генерируется в `tools/design/i18n/format.js`.

use std::fmt::Write as _;

use crate::LOCALES;

/// Формат золотых векторов.
pub const VECTORS_FORMAT: &str = "PH i18n-format-v1";
/// Генерируемый JS-форматтер.
pub const JS_PATH: &str = "tools/design/i18n/format.js";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Rules {
    group: &'static str,
    decimal: &'static str,
    date_order: [usize; 3],
    date_sep: &'static str,
    byte_units: [&'static str; 5],
}

fn rules(locale: &str) -> Result<Rules, String> {
    match locale {
        "en" => Ok(Rules {
            group: ",",
            decimal: ".",
            date_order: [0, 1, 2],
            date_sep: "-",
            byte_units: ["B", "KiB", "MiB", "GiB", "TiB"],
        }),
        "ru" => Ok(Rules {
            group: "\u{00A0}",
            decimal: ",",
            date_order: [2, 1, 0],
            date_sep: ".",
            byte_units: ["Б", "КиБ", "МиБ", "ГиБ", "ТиБ"],
        }),
        "zh" => Ok(Rules {
            group: ",",
            decimal: ".",
            date_order: [0, 1, 2],
            date_sep: "-",
            byte_units: ["B", "KiB", "MiB", "GiB", "TiB"],
        }),
        other => Err(format!("неподдерживаемая локаль: {other}")),
    }
}

fn pow10(exp: u8) -> u128 {
    let mut value = 1u128;
    for _ in 0..exp {
        value *= 10;
    }
    value
}

fn grouped(integer: u128, group: &str) -> String {
    let digits = integer.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push_str(group);
        }
        out.push(ch);
    }
    out
}

/// Форматирует целое и дробную часть (без float): `format_number("ru", 1234567, 50, 2)` → `1 234 567,50`.
pub fn format_number(
    locale: &str,
    integer: u128,
    frac: u128,
    frac_digits: u8,
) -> Result<String, String> {
    let r = rules(locale)?;
    if frac_digits > 12 || (frac_digits > 0 && frac >= pow10(frac_digits)) {
        return Err("дробная часть выходит за разрядность".to_owned());
    }
    let mut out = grouped(integer, r.group);
    if frac_digits > 0 {
        let _ = write!(
            out,
            "{}{:0width$}",
            r.decimal,
            frac,
            width = frac_digits as usize
        );
    }
    Ok(out)
}

/// Форматирует сумму из младших единиц (`minor_units`), без потери точности.
/// `currency` — технический код (`PHC`, `BTC`), не переводится.
pub fn format_amount(
    locale: &str,
    minor_units: u128,
    decimals: u8,
    currency: &str,
) -> Result<String, String> {
    if currency.is_empty() || currency.len() > 16 {
        return Err("неверный код валюты".to_owned());
    }
    let divisor = pow10(decimals);
    let integer = minor_units / divisor;
    let frac = minor_units % divisor;
    Ok(format!(
        "{} {}",
        format_number(locale, integer, frac, decimals)?,
        currency
    ))
}

/// Форматирует UTC ISO-8601 (`YYYY-MM-DDTHH:MM:SSZ`) без локального времени.
pub fn format_datetime(locale: &str, utc_iso: &str) -> Result<String, String> {
    let r = rules(locale)?;
    let bytes = utc_iso.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return Err("ожидается UTC ISO-8601 вида YYYY-MM-DDTHH:MM:SSZ".to_owned());
    }
    let part = |start: usize, end: usize| -> Result<u32, String> {
        let text =
            std::str::from_utf8(&bytes[start..end]).map_err(|_| "не ASCII в дате".to_owned())?;
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err("не цифра в дате".to_owned());
        }
        text.parse::<u32>()
            .map_err(|_| "число вне диапазона".to_owned())
    };
    let year = part(0, 4)?;
    let month = part(5, 7)?;
    let day = part(8, 10)?;
    let hour = part(11, 13)?;
    let minute = part(14, 16)?;
    let second = part(17, 19)?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return Err("дата вне календарного диапазона".to_owned());
    }
    let date_parts = [year, month, day];
    let mut out = String::new();
    for (index, pos) in r.date_order.iter().enumerate() {
        if index > 0 {
            out.push_str(r.date_sep);
        }
        let _ = write!(
            out,
            "{:0width$}",
            date_parts[*pos],
            width = if *pos == 0 { 4 } else { 2 }
        );
    }
    let _ = write!(out, " {hour:02}:{minute:02}:{second:02}");
    Ok(out)
}

/// Форматирует байты по основанию 1024, целочисленно (округление до десятых).
pub fn format_bytes(locale: &str, bytes: u64) -> Result<String, String> {
    let r = rules(locale)?;
    let mut unit = 0usize;
    let mut divisor = 1u128;
    while unit + 1 < r.byte_units.len() && (bytes as u128) >= divisor * 1024 {
        divisor *= 1024;
        unit += 1;
    }
    let value = bytes as u128;
    if unit == 0 {
        return Ok(format!(
            "{} {}",
            grouped(value, r.group),
            r.byte_units[unit]
        ));
    }
    let tenths = (value * 10 + divisor / 2) / divisor;
    Ok(format!(
        "{} {}",
        format_number(locale, tenths / 10, tenths % 10, 1)?,
        r.byte_units[unit]
    ))
}

/// Детерминированный набор золотых векторов (JSON) для всех трёх локалей.
pub fn format_vectors() -> String {
    let mut out = String::from("{\n");
    let _ = writeln!(out, "  \"format\": \"{VECTORS_FORMAT}\",");
    out.push_str("  \"cases\": [\n");
    let mut first = true;
    for locale in LOCALES {
        for (integer, frac, digits) in [(0u128, 0u128, 0u8), (1234567, 50, 2), (99, 5, 1)] {
            emit_case(
                &mut out,
                &mut first,
                locale,
                "number",
                &format!("{integer}:{frac}:{digits}"),
                &format_number(locale, integer, frac, digits).expect("golden"),
            );
        }
        emit_case(
            &mut out,
            &mut first,
            locale,
            "amount",
            "123456789:2:PHC",
            &format_amount(locale, 123456789, 2, "PHC").expect("golden"),
        );
        emit_case(
            &mut out,
            &mut first,
            locale,
            "datetime",
            "2026-12-29T14:05:09Z",
            &format_datetime(locale, "2026-12-29T14:05:09Z").expect("golden"),
        );
        for bytes in [0u64, 1024, 1536, 1048576, 2684354560] {
            emit_case(
                &mut out,
                &mut first,
                locale,
                "bytes",
                &bytes.to_string(),
                &format_bytes(locale, bytes).expect("golden"),
            );
        }
    }
    out.push_str("\n  ]\n}\n");
    out
}

fn emit_case(
    out: &mut String,
    first: &mut bool,
    locale: &str,
    kind: &str,
    input: &str,
    expected: &str,
) {
    if !*first {
        out.push_str(",\n");
    }
    *first = false;
    let _ = writeln!(
        out,
        "    {{\"locale\": \"{locale}\", \"kind\": \"{kind}\", \"input\": \"{input}\", \"expected\": \"{}\"}}",
        crate::lint::json_string(expected)
    );
}

/// Детерминированная генерация `tools/design/i18n/format.js` (зеркало Rust-форматтера).
pub fn format_js() -> String {
    let mut out = String::new();
    out.push_str("// Generated by ph_i18n from crates/ph_i18n/src/format.rs — DO NOT EDIT\n");
    out.push_str(
        "// PH-S4B-U09: детерминированный форматтер, целочисленный, без Intl/float/wall-clock.\n",
    );
    out.push_str("(function (global) {\n");
    out.push_str("  'use strict';\n");
    out.push_str("  var RULES = {\n");
    out.push_str("    en: { group: ',', decimal: '.', order: [0, 1, 2], sep: '-', units: ['B', 'KiB', 'MiB', 'GiB', 'TiB'] },\n");
    out.push_str("    ru: { group: '\\u00A0', decimal: ',', order: [2, 1, 0], sep: '.', units: ['\\u0411', '\\u041A\\u0438\\u0411', '\\u041C\\u0438\\u0411', '\\u0413\\u0438\\u0411', '\\u0422\\u0438\\u0411'] },\n");
    out.push_str("    zh: { group: ',', decimal: '.', order: [0, 1, 2], sep: '-', units: ['B', 'KiB', 'MiB', 'GiB', 'TiB'] }\n");
    out.push_str("  };\n");
    out.push_str("  function rules(locale) {\n");
    out.push_str("    if (!Object.prototype.hasOwnProperty.call(RULES, locale)) { throw new Error('unsupported locale: ' + locale); }\n");
    out.push_str("    return RULES[locale];\n");
    out.push_str("  }\n");
    out.push_str("  function grouped(value, group) {\n");
    out.push_str("    var digits = String(value);\n    var out = '';\n");
    out.push_str("    for (var i = 0; i < digits.length; i++) {\n");
    out.push_str("      if (i > 0 && (digits.length - i) % 3 === 0) { out += group; }\n");
    out.push_str("      out += digits[i];\n    }\n    return out;\n  }\n");
    out.push_str("  function formatNumber(locale, integer, frac, digits) {\n");
    out.push_str("    var r = rules(locale);\n");
    out.push_str("    if (!Number.isSafeInteger(integer) || !Number.isSafeInteger(frac) || integer < 0 || frac < 0) { throw new Error('integer inputs required'); }\n");
    out.push_str("    var out = grouped(integer, r.group);\n");
    out.push_str(
        "    if (digits > 0) { out += r.decimal + String(frac).padStart(digits, '0'); }\n",
    );
    out.push_str("    return out;\n  }\n");
    out.push_str("  function formatAmount(locale, minorUnits, decimals, currency) {\n");
    out.push_str("    var divisor = Math.pow(10, decimals);\n");
    out.push_str("    return formatNumber(locale, Math.floor(minorUnits / divisor), minorUnits % divisor, decimals) + ' ' + currency;\n");
    out.push_str("  }\n");
    out.push_str("  function formatDatetime(locale, utcIso) {\n");
    out.push_str("    var r = rules(locale);\n");
    out.push_str(
        "    var m = /^(\\d{4})-(\\d{2})-(\\d{2})T(\\d{2}):(\\d{2}):(\\d{2})Z$/.exec(utcIso);\n",
    );
    out.push_str("    if (!m) { throw new Error('expected UTC ISO-8601'); }\n");
    out.push_str("    var date = [m[1], m[2], m[3]];\n");
    out.push_str("    return r.order.map(function (i) { return date[i]; }).join(r.sep) + ' ' + m[4] + ':' + m[5] + ':' + m[6];\n");
    out.push_str("  }\n");
    out.push_str("  function formatBytes(locale, bytes) {\n");
    out.push_str("    var r = rules(locale);\n");
    out.push_str("    var unit = 0, divisor = 1;\n");
    out.push_str("    while (unit + 1 < r.units.length && bytes >= divisor * 1024) { divisor *= 1024; unit++; }\n");
    out.push_str("    if (unit === 0) { return grouped(bytes, r.group) + ' ' + r.units[unit]; }\n");
    out.push_str("    var tenths = Math.floor((bytes * 10 + divisor / 2) / divisor);\n");
    out.push_str("    return formatNumber(locale, Math.floor(tenths / 10), tenths % 10, 1) + ' ' + r.units[unit];\n");
    out.push_str("  }\n");
    out.push_str("  global.PH_FORMAT = { number: formatNumber, amount: formatAmount, datetime: formatDatetime, bytes: formatBytes };\n");
    out.push_str("})(typeof window !== 'undefined' ? window : globalThis);\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_and_amount_are_locale_specific_and_integer_only() {
        assert_eq!(format_number("en", 1234567, 50, 2).unwrap(), "1,234,567.50");
        assert_eq!(
            format_number("ru", 1234567, 50, 2).unwrap(),
            "1\u{00A0}234\u{00A0}567,50"
        );
        assert_eq!(format_number("zh", 1234567, 50, 2).unwrap(), "1,234,567.50");
        assert_eq!(
            format_amount("ru", 123456789, 2, "PHC").unwrap(),
            "1\u{00A0}234\u{00A0}567,89 PHC"
        );
        assert!(format_number("en", 1, 10, 1).is_err());
        assert!(format_number("xx", 1, 0, 0).is_err());
        assert!(format_amount("en", 1, 2, "").is_err());
    }

    #[test]
    fn datetime_uses_utc_only_and_rejects_malformed_input() {
        assert_eq!(
            format_datetime("en", "2026-12-29T14:05:09Z").unwrap(),
            "2026-12-29 14:05:09"
        );
        assert_eq!(
            format_datetime("ru", "2026-12-29T14:05:09Z").unwrap(),
            "29.12.2026 14:05:09"
        );
        assert_eq!(
            format_datetime("zh", "2026-12-29T14:05:09Z").unwrap(),
            "2026-12-29 14:05:09"
        );
        assert!(format_datetime("ru", "2026-12-29T14:05:09+03:00").is_err());
        assert!(format_datetime("ru", "2026-13-29T14:05:09Z").is_err());
    }

    #[test]
    fn bytes_are_integer_and_locale_specific() {
        assert_eq!(format_bytes("en", 1536).unwrap(), "1.5 KiB");
        assert_eq!(format_bytes("ru", 1536).unwrap(), "1,5 КиБ");
        assert_eq!(format_bytes("zh", 1048576).unwrap(), "1.0 MiB");
        assert_eq!(format_bytes("en", 512).unwrap(), "512 B");
    }

    #[test]
    fn vectors_and_js_are_deterministic() {
        assert_eq!(format_vectors(), format_vectors());
        assert_eq!(format_js(), format_js());
        assert!(format_vectors().contains(VECTORS_FORMAT));
        assert!(format_js().contains("global.PH_FORMAT"));
    }
}
