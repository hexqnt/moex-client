use std::collections::HashMap;

use serde::Deserialize;

use crate::models::{SecId, SecuritySnapshot, SnapshotLast};

use super::{IssTable, MoexError, parse_json};

#[derive(Debug, Deserialize)]
/// Ответ объединённого endpoint `securities + marketdata`.
struct BoardSecuritySnapshotsResponse {
    securities: IssTable<BoardSecurityRow>,
    marketdata: IssTable<BoardMarketDataRow>,
}

#[derive(Debug, Deserialize)]
/// Wire-строка таблицы `securities` для режима snapshot.
struct BoardSecurityRow(String, Option<i64>);

#[derive(Debug, Deserialize)]
/// Wire-строка таблицы `marketdata` для режима snapshot.
struct BoardMarketDataRow(String, Option<f64>);

pub(in crate::moex) fn decode_board_security_snapshots_json_with_endpoint(
    payload: &str,
    endpoint: &str,
) -> Result<Vec<SecuritySnapshot>, MoexError> {
    let payload: BoardSecuritySnapshotsResponse = parse_json(payload, endpoint)?;

    let invalid_row = |table, row, source| MoexError::InvalidSecuritySnapshot {
        endpoint: endpoint.into(),
        table,
        row,
        source,
    };
    let mut last_by_secid = HashMap::with_capacity(payload.marketdata.data.len());
    for (row, BoardMarketDataRow(secid, last)) in payload.marketdata.data.into_iter().enumerate() {
        let last = SnapshotLast::try_from(last)
            .map_err(|source| invalid_row("marketdata", row, source))?;
        let secid = SecId::try_from(secid)
            .map_err(|source| invalid_row("marketdata", row, source.into()))?;
        last_by_secid.insert(secid, last);
    }

    // В худшем случае таблицы не пересекаются по SECID, поэтому итог содержит
    // сумму строк обеих таблиц. Резервируем её сразу, исключая рост Vec.
    let snapshot_capacity = payload
        .securities
        .data
        .len()
        .saturating_add(last_by_secid.len());
    let mut snapshots = Vec::with_capacity(snapshot_capacity);
    for (row, BoardSecurityRow(secid, lot_size_raw)) in
        payload.securities.data.into_iter().enumerate()
    {
        let secid = SecId::try_from(secid)
            .map_err(|source| invalid_row("securities", row, source.into()))?;
        let lot_size = SecuritySnapshot::parse_lot_size(lot_size_raw)
            .map_err(|source| invalid_row("securities", row, source))?;
        let last = last_by_secid.remove(&secid).unwrap_or_default();
        snapshots.push(SecuritySnapshot::from_parts(secid, lot_size, last));
    }

    snapshots.extend(
        last_by_secid
            .into_iter()
            .map(|(secid, last)| SecuritySnapshot::from_parts(secid, None, last)),
    );

    Ok(snapshots)
}

#[cfg(test)]
mod tests;
