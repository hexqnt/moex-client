//! Общие преобразования JSON и составные ответы ISS.

mod raw;
mod snapshots;

use super::MoexError;

pub use raw::{RawTableView, RawTables, raw_table_rows_json, raw_table_view_json, raw_tables_json};
pub(super) use snapshots::decode_board_security_snapshots_json_with_endpoint;

pub(super) fn parse_json<'de, T: serde::Deserialize<'de>>(
    payload: &'de str,
    endpoint: &str,
) -> Result<T, MoexError> {
    serde_json::from_str(payload).map_err(|source| MoexError::Decode {
        endpoint: endpoint.into(),
        source,
    })
}

#[inline]
pub(super) fn convert_rows<Wire, Model: TryFrom<Wire>>(
    rows: Vec<Wire>,
    invalid_row: impl Fn(usize, Model::Error) -> MoexError,
) -> Result<Vec<Model>, MoexError> {
    rows.into_iter()
        .enumerate()
        .map(|(row, wire)| Model::try_from(wire).map_err(|source| invalid_row(row, source)))
        .collect()
}

#[derive(Debug, serde::Deserialize)]
/// Универсальное представление табличного блока ISS (`...: { data: [...] }`).
pub(super) struct IssTable<T> {
    pub(super) data: Vec<T>,
}
