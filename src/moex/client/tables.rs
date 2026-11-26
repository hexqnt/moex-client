use super::*;

macro_rules! table_endpoint {
    ($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $result:ty,
     $variant:ident $({ $($field:ident),+ })?, $decode:ident) => {
        table_endpoint!(@impl "blocking", BlockingMoexClient, blocking, [],
            $(#[$doc])* $name($($arg: $ty),*) -> $result, $variant $({ $($field),+ })?, $decode);
        table_endpoint!(@impl "async", AsyncMoexClient, asynchronous, [async],
            $(#[$doc])* $name($($arg: $ty),*) -> $result, $variant $({ $($field),+ })?, $decode);
    };
    (@impl $feature:literal, $client:ty, $mode:ident, [$($asyncness:tt)?],
     $(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $result:ty,
     $variant:ident $({ $($field:ident),+ })?, $decode:ident) => {
        #[cfg(feature = $feature)]
        impl $client {
            $(#[$doc])*
            pub $($asyncness)? fn $name(&self, $($arg: &$ty),*) -> Result<$result, MoexError> {
                let request = IssEndpoint::$variant $({ $($field),+ })?.into();
                await_result!($mode, self.fetch_table(&request, |_| {}, $decode))
            }
        }
    };
}

table_endpoint!(
    /// Получить список индексов из таблицы `indices`.
    indexes() -> Vec<Index>, Indexes,
    decode_indexes_json_with_endpoint
);
table_endpoint!(
    /// Получить обороты ISS (`/iss/turnovers`).
    turnovers() -> Vec<Turnover>, Turnovers,
    decode_turnovers_json_with_endpoint
);
table_endpoint!(
    /// Получить обороты ISS по движку (`/iss/engines/{engine}/turnovers`).
    engine_turnovers(engine: EngineName) -> Vec<Turnover>, EngineTurnovers { engine },
    decode_turnovers_json_with_endpoint
);
table_endpoint!(
    /// Получить доступные торговые движки ISS (`engines`).
    engines() -> Vec<Engine>, Engines,
    decode_engines_json_with_endpoint
);
table_endpoint!(
    /// Получить рынки (`markets`) для заданного движка.
    markets(engine: EngineName) -> Vec<Market>, Markets { engine },
    decode_markets_json_with_endpoint
);
table_endpoint!(
    /// Получить режимы торгов (`boards`) для пары движок/рынок.
    boards(engine: EngineName, market: MarketName) -> Vec<Board>, Boards { engine, market },
    decode_boards_json_with_endpoint
);
table_endpoint!(
    /// Получить режимы торгов инструмента (`boards`) из endpoint `securities/{secid}`.
    security_boards(security: SecId) -> Vec<SecurityBoard>, SecurityBoards { security },
    decode_security_boards_json_with_endpoint
);
table_endpoint!(
    /// Получить карточку инструмента (`securities`). Возвращает `Ok(None)`, если таблица пуста.
    security_info(security: SecId) -> Option<Security>, SecurityInfo { security },
    decode_single_security
);
table_endpoint!(
    /// Получить карточку инструмента на уровне рынка. Возвращает `Ok(None)`, если таблица пуста.
    market_security_info(engine: EngineName, market: MarketName, security: SecId) -> Option<Security>, MarketSecurityInfo { engine, market, security },
    decode_single_security
);
table_endpoint!(
    /// Получить снимки инструментов (`LOTSIZE` и `LAST`) для режима торгов.
    board_snapshots(engine: EngineName, market: MarketName, board: BoardId) -> Vec<SecuritySnapshot>, BoardSecuritySnapshots { engine, market, board },
    decode_board_security_snapshots_json_with_endpoint
);
table_endpoint!(
    /// Получить стакан на уровне рынка (`orderbook`) по первой странице ISS.
    market_orderbook(engine: EngineName, market: MarketName) -> Vec<OrderbookLevel>, MarketOrderbook { engine, market },
    decode_orderbook_json_with_endpoint
);
table_endpoint!(
    /// Получить текущий стакан (`orderbook`) по инструменту.
    orderbook(engine: EngineName, market: MarketName, board: BoardId, security: SecId) -> Vec<OrderbookLevel>, Orderbook { engine, market, board, security },
    decode_orderbook_json_with_endpoint
);
table_endpoint!(
    /// Получить доступные границы свечей (`candleborders`) по инструменту.
    candle_borders(engine: EngineName, market: MarketName, security: SecId) -> Vec<CandleBorder>, CandleBorders { engine, market, security },
    decode_candle_borders_json_with_endpoint
);
#[cfg(feature = "history")]
table_endpoint!(
    /// Получить диапазон доступных исторических дат по инструменту и board. Возвращает `Ok(None)`, если таблица пуста.
    history_dates(engine: EngineName, market: MarketName, board: BoardId, security: SecId) -> Option<HistoryDates>, HistoryDates { engine, market, board, security },
    decode_single_history_dates
);

fn decode_single_security(payload: &str, endpoint: &str) -> Result<Option<Security>, MoexError> {
    optional_single(
        decode_securities_json_with_endpoint(payload, endpoint)?,
        |row_count| MoexError::UnexpectedSecurityRows {
            endpoint: endpoint.into(),
            row_count,
        },
    )
}

#[cfg(feature = "history")]
fn decode_single_history_dates(
    payload: &str,
    endpoint: &str,
) -> Result<Option<HistoryDates>, MoexError> {
    optional_single(
        decode_history_dates_json_with_endpoint(payload, endpoint)?,
        |row_count| MoexError::UnexpectedHistoryDatesRows {
            endpoint: endpoint.into(),
            row_count,
        },
    )
}

fn optional_single<T>(
    mut rows: Vec<T>,
    unexpected_rows: impl FnOnce(usize) -> MoexError,
) -> Result<Option<T>, MoexError> {
    match rows.len() {
        0 | 1 => Ok(rows.pop()),
        count => Err(unexpected_rows(count)),
    }
}

#[cfg(test)]
mod tests;
