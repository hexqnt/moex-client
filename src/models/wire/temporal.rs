use std::borrow::Cow;

use chrono::format::{Item, Numeric, Pad, Parsed, parse};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime, ParseResult};
use serde::{Deserialize, Deserializer};

// Статический datetime-формат и его date/time-срезы исключают повторный разбор strftime для каждого поля.
const DATETIME_ITEMS: &[Item<'static>] = &[
    Item::Numeric(Numeric::Year, Pad::Zero),
    Item::Literal("-"),
    Item::Numeric(Numeric::Month, Pad::Zero),
    Item::Literal("-"),
    Item::Numeric(Numeric::Day, Pad::Zero),
    Item::Space(" "),
    Item::Numeric(Numeric::Hour, Pad::Zero),
    Item::Literal(":"),
    Item::Numeric(Numeric::Minute, Pad::Zero),
    Item::Literal(":"),
    Item::Numeric(Numeric::Second, Pad::Zero),
];
const DATE_ITEMS: &[Item<'static>] = DATETIME_ITEMS.split_at(5).0;
const TIME_ITEMS: &[Item<'static>] = DATETIME_ITEMS.split_at(6).1;

// Заимствуем неэкранированный JSON-текст; для escape-последовательностей и owned-ввода serde сохраняет владение.
#[derive(Deserialize)]
#[serde(transparent)]
struct IssText<'a>(#[serde(borrow)] Cow<'a, str>);

fn parse_temporal<T>(
    raw: &str,
    items: &[Item<'_>],
    convert: impl FnOnce(&Parsed) -> ParseResult<T>,
) -> ParseResult<T> {
    let mut parsed = Parsed::new();
    parse(&mut parsed, raw, items.iter())?;
    convert(&parsed)
}

macro_rules! temporal_serde {
    ($module:ident, $value:ty, $items:ident, $convert:expr) => {
        pub(super) mod $module {
            use super::*;

            pub fn deserialize<'de, D>(deserializer: D) -> Result<$value, D::Error>
            where
                D: Deserializer<'de>,
            {
                let raw = IssText::deserialize(deserializer)?.0;
                parse_temporal(raw.trim(), $items, $convert).map_err(serde::de::Error::custom)
            }
        }
    };
    (optional $module:ident, $value:ty, $items:ident, $convert:expr) => {
        pub(super) mod $module {
            use super::*;

            pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<$value>, D::Error>
            where
                D: Deserializer<'de>,
            {
                let raw = Option::<IssText<'de>>::deserialize(deserializer)?;
                match raw {
                    None => Ok(None),
                    Some(raw) => {
                        let raw = raw.0.trim();
                        if raw.is_empty() {
                            Ok(None)
                        } else {
                            parse_temporal(raw, $items, $convert)
                                .map(Some)
                                .map_err(serde::de::Error::custom)
                        }
                    }
                }
            }
        }
    };
}

temporal_serde!(optional optional_date, NaiveDate, DATE_ITEMS, Parsed::to_naive_date);
temporal_serde!(datetime_serde, NaiveDateTime, DATETIME_ITEMS, |parsed| {
    parsed.to_naive_datetime_with_offset(0)
});
temporal_serde!(optional optional_datetime_serde, NaiveDateTime, DATETIME_ITEMS, |parsed| parsed.to_naive_datetime_with_offset(0));
temporal_serde!(date_serde, NaiveDate, DATE_ITEMS, Parsed::to_naive_date);
temporal_serde!(time_serde, NaiveTime, TIME_ITEMS, Parsed::to_naive_time);

#[cfg(test)]
mod tests;
