//! Транспортно-независимые декодеры ISS JSON.

use crate::models::{
    Board, BoardRow, Candle, CandleBorder, CandleBorderRow, CandleRow, Engine, EngineRow, Index,
    IndexAnalytics, IndexAnalyticsRow, IndexRow, Market, MarketRow, OrderbookLevel,
    OrderbookLevelRow, SecStat, SecStatRow, Security, SecurityBoard, SecurityBoardRow, SecurityRow,
    SecuritySnapshot, Trade, TradeRow, Turnover, TurnoverRow,
};
#[cfg(feature = "news")]
use crate::models::{Event, EventRow, SiteNews, SiteNewsRow};
#[cfg(feature = "history")]
use crate::models::{HistoryDates, HistoryDatesRow, HistoryRecord};

use super::MoexError;
use super::constants::*;
use super::payload::{
    IssTable, convert_rows, decode_board_security_snapshots_json_with_endpoint, parse_json,
};

pub use super::payload::{
    RawTableView, RawTables, raw_table_rows_json, raw_table_view_json, raw_tables_json,
};

macro_rules! table_decoders {
    ($($(#[cfg($cfg:meta)])? #[doc = $doc:literal] $public:ident => $name:ident: $response:ident.$table:ident, $wire:ty => $model:ty, $error:ident, $path:ident;)*) => {
        $(
            $(#[cfg($cfg)])?
            #[doc = $doc]
            pub fn $public(payload: &str) -> Result<Vec<$model>, MoexError> {
                $name(payload, $path)
            }

            $(#[cfg($cfg)])?
            pub(super) fn $name(payload: &str, endpoint: &str) -> Result<Vec<$model>, MoexError> {
                // Derive сохраняет диагностику отсутствующих и повторных блоков serde.
                #[derive(serde::Deserialize)]
                struct $response {
                    $table: IssTable<$wire>,
                }

                let payload: $response = parse_json(payload, endpoint)?;
                convert_rows(payload.$table.data, |row, source| MoexError::$error {
                    endpoint: endpoint.into(),
                    row,
                    source,
                })
            }
        )*
    };
}

table_decoders! {
    /// Разобрать JSON-представление `indices` ISS в доменные типы.
    indexes_json => decode_indexes_json_with_endpoint: IndexesResponse.indices, IndexRow => Index, InvalidIndex, INDEXES_ENDPOINT;
    /// Разобрать JSON-представление `engines` ISS в доменные типы.
    engines_json => decode_engines_json_with_endpoint: EnginesResponse.engines, EngineRow => Engine, InvalidEngine, ENGINES_ENDPOINT;
    /// Разобрать JSON-представление `markets` ISS в доменные типы.
    markets_json => decode_markets_json_with_endpoint: MarketsResponse.markets, MarketRow => Market, InvalidMarket, MARKETS_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `boards` ISS в доменные типы.
    boards_json => decode_boards_json_with_endpoint: BoardsResponse.boards, BoardRow => Board, InvalidBoard, BOARDS_ENDPOINT_TEMPLATE;
    /// Разобрать JSON `boards` из `securities/{secid}` в доменные типы.
    security_boards_json => decode_security_boards_json_with_endpoint: SecurityBoardsResponse.boards, SecurityBoardRow => SecurityBoard, InvalidSecurityBoard, SECURITY_BOARDS_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `securities` ISS в доменные типы.
    securities_json => decode_securities_json_with_endpoint: SecuritiesResponse.securities, SecurityRow => Security, InvalidSecurity, SECURITIES_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `orderbook` ISS в доменные типы.
    orderbook_json => decode_orderbook_json_with_endpoint: OrderbookResponse.orderbook, OrderbookLevelRow => OrderbookLevel, InvalidOrderbook, ORDERBOOK_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `candleborders` ISS в доменные типы.
    candle_borders_json => decode_candle_borders_json_with_endpoint: CandleBordersResponse.borders, CandleBorderRow => CandleBorder, InvalidCandleBorder, CANDLEBORDERS_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `candles` ISS в доменные типы.
    candles_json => decode_candles_json_with_endpoint: CandlesResponse.candles, CandleRow => Candle, InvalidCandle, CANDLES_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `trades` ISS в доменные типы.
    trades_json => decode_trades_json_with_endpoint: TradesResponse.trades, TradeRow => Trade, InvalidTrade, TRADES_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `analytics` ISS в доменные типы.
    index_analytics_json => decode_index_analytics_json_with_endpoint: IndexAnalyticsResponse.analytics, IndexAnalyticsRow => IndexAnalytics, InvalidIndexAnalytics, INDEX_ANALYTICS_ENDPOINT_TEMPLATE;
    /// Разобрать JSON-представление `turnovers` ISS в доменные типы.
    turnovers_json => decode_turnovers_json_with_endpoint: TurnoversResponse.turnovers, TurnoverRow => Turnover, InvalidTurnover, TURNOVERS_ENDPOINT;
    /// Разобрать JSON-представление `secstats` ISS в доменные типы.
    secstats_json => decode_secstats_json_with_endpoint: SecStatsResponse.secstats, SecStatRow => SecStat, InvalidSecStat, SECSTATS_ENDPOINT_TEMPLATE;
    #[cfg(feature = "history")]
    /// Разобрать JSON-представление `history/.../dates` ISS в доменные типы.
    history_dates_json => decode_history_dates_json_with_endpoint: HistoryDatesResponse.dates, HistoryDatesRow => HistoryDates, InvalidHistoryDates, HISTORY_DATES_ENDPOINT_TEMPLATE;
    #[cfg(feature = "news")]
    /// Разобрать JSON-представление `sitenews` ISS в доменные типы.
    sitenews_json => decode_sitenews_json_with_endpoint: SiteNewsResponse.sitenews, SiteNewsRow => SiteNews, InvalidSiteNews, SITENEWS_ENDPOINT;
    #[cfg(feature = "news")]
    /// Разобрать JSON-представление `events` ISS в доменные типы.
    events_json => decode_events_json_with_endpoint: EventsResponse.events, EventRow => Event, InvalidEvent, EVENTS_ENDPOINT;
}

/// Разобрать JSON `securities+marketdata` в снимки инструментов.
pub fn board_security_snapshots_json(payload: &str) -> Result<Vec<SecuritySnapshot>, MoexError> {
    decode_board_security_snapshots_json_with_endpoint(payload, SECURITIES_ENDPOINT_TEMPLATE)
}

#[cfg(feature = "history")]
/// Разобрать JSON-представление `history` ISS в доменные типы.
pub fn history_json(payload: &str) -> Result<Vec<HistoryRecord>, MoexError> {
    decode_history_json_with_endpoint(payload, HISTORY_ENDPOINT_TEMPLATE)
}

#[cfg(feature = "history")]
pub(super) fn decode_history_json_with_endpoint(
    payload: &str,
    endpoint: &str,
) -> Result<Vec<HistoryRecord>, MoexError> {
    let rows: Vec<crate::models::HistoryRow> = raw_table_rows_json(payload, endpoint, "history")?;
    convert_rows(rows, |row, source| MoexError::InvalidHistory {
        endpoint: endpoint.into(),
        row,
        source,
    })
}
