//! Типизированные пути и таблицы ISS.

use std::borrow::Cow;

use crate::models::{BoardId, EngineName, IndexId, MarketName, SecId};

use super::constants::*;

// Каждый вариант связывает аргументы пути и выборку таблиц для обоих режимов клиента.
macro_rules! endpoints {
    ($($(#[doc = $doc:literal])+ $(#[cfg($cfg:meta)])? $variant:ident $({ $($arg:ident: $ty:ty),+ })? => $path:ident, $table:ident;)*) => {
        /// Типизированное описание ISS endpoint-а для raw-запросов.
        ///
        /// Позволяет строить raw-запросы без ручной сборки строк пути.
        #[derive(Debug, Clone, Copy)]
        pub enum IssEndpoint<'a> {
            $($(#[doc = $doc])+ $(#[cfg($cfg)])? $variant $({ $($arg: &'a $ty),+ })?,)*
        }

        impl IssEndpoint<'_> {
            /// Построить относительный endpoint-path (`*.json`) для raw-запроса.
            pub fn path(self) -> String {
                self.request_path().into_owned()
            }

            /// Таблица по умолчанию для `iss.only`, если endpoint описывает единственную цель выборки.
            pub fn default_table(self) -> Option<&'static str> {
                Some(self.table_selection().name())
            }

            pub(super) fn request_path(self) -> Cow<'static, str> {
                match self {
                    $($(#[cfg($cfg)])? Self::$variant $({ $($arg),+ })? => {
                        endpoints!(@path $path $(( $($arg),+ ))?)
                    },)*
                }
            }

            pub(super) fn table_selection(self) -> TableSelection {
                match self {
                    $($(#[cfg($cfg)])? Self::$variant $( { $($arg: _),+ } )? => TableSelection::$table,)*
                }
            }
        }
    };
    (@path $path:ident) => { Cow::Borrowed($path) };
    (@path $path:ident ($($arg:ident),+)) => { Cow::Owned($path($($arg),+)) };
}

endpoints! {
    /// `/iss/statistics/engines/stock/markets/index/analytics.json` (`indices`).
    Indexes => INDEXES_ENDPOINT, Indices;
    /// `/iss/statistics/engines/stock/markets/index/analytics/{indexid}.json` (`analytics`).
    IndexAnalytics { indexid: IndexId } => index_analytics_endpoint, Analytics;
    /// `/iss/turnovers.json` (`turnovers`).
    Turnovers => TURNOVERS_ENDPOINT, Turnovers;
    /// `/iss/engines/{engine}/turnovers.json` (`turnovers`).
    EngineTurnovers { engine: EngineName } => engine_turnovers_endpoint, Turnovers;
    /// `/iss/engines.json` (`engines`).
    Engines => ENGINES_ENDPOINT, Engines;
    /// `/iss/engines/{engine}/markets.json` (`markets`).
    Markets { engine: EngineName } => markets_endpoint, Markets;
    /// `/iss/engines/{engine}/markets/{market}/boards.json` (`boards`).
    Boards { engine: EngineName, market: MarketName } => boards_endpoint, Boards;
    /// `/iss/securities.json` (`securities`).
    GlobalSecurities => GLOBAL_SECURITIES_ENDPOINT, Securities;
    /// `/iss/securities/{secid}.json` (`securities`).
    SecurityInfo { security: SecId } => security_endpoint, Securities;
    /// `/iss/securities/{secid}.json` (`boards`).
    SecurityBoards { security: SecId } => security_endpoint, SecurityBoards;
    /// `/iss/engines/{engine}/markets/{market}/securities.json` (`securities`).
    MarketSecurities { engine: EngineName, market: MarketName } => market_securities_endpoint, Securities;
    /// `/iss/engines/{engine}/markets/{market}/securities/{secid}.json` (`securities`).
    MarketSecurityInfo { engine: EngineName, market: MarketName, security: SecId } => market_security_endpoint, Securities;
    /// `/iss/engines/{engine}/markets/{market}/orderbook.json` (`orderbook`).
    MarketOrderbook { engine: EngineName, market: MarketName } => market_orderbook_endpoint, Orderbook;
    /// `/iss/engines/{engine}/markets/{market}/trades.json` (`trades`).
    MarketTrades { engine: EngineName, market: MarketName } => market_trades_endpoint, Trades;
    /// `/iss/engines/{engine}/markets/{market}/secstats.json` (`secstats`).
    SecStats { engine: EngineName, market: MarketName } => secstats_endpoint, SecStats;
    /// `/iss/engines/{engine}/markets/{market}/boards/{board}/securities.json` (`securities`).
    Securities { engine: EngineName, market: MarketName, board: BoardId } => securities_endpoint, Securities;
    /// `/iss/engines/{engine}/markets/{market}/boards/{board}/securities.json` (`securities,marketdata`).
    BoardSecuritySnapshots { engine: EngineName, market: MarketName, board: BoardId } => securities_endpoint, Snapshots;
    /// `/iss/engines/{engine}/markets/{market}/boards/{board}/securities/{secid}/orderbook.json` (`orderbook`).
    Orderbook { engine: EngineName, market: MarketName, board: BoardId, security: SecId } => orderbook_endpoint, Orderbook;
    /// `/iss/engines/{engine}/markets/{market}/boards/{board}/securities/{secid}/trades.json` (`trades`).
    Trades { engine: EngineName, market: MarketName, board: BoardId, security: SecId } => trades_endpoint, Trades;
    /// `/iss/engines/{engine}/markets/{market}/boards/{board}/securities/{secid}/candles.json` (`candles`).
    Candles { engine: EngineName, market: MarketName, board: BoardId, security: SecId } => candles_endpoint, Candles;
    /// `/iss/engines/{engine}/markets/{market}/securities/{secid}/candleborders.json` (`borders`).
    CandleBorders { engine: EngineName, market: MarketName, security: SecId } => candleborders_endpoint, CandleBorders;
    /// `/iss/sitenews.json` (`sitenews`).
    #[cfg(feature = "news")]
    SiteNews => SITENEWS_ENDPOINT, SiteNews;
    /// `/iss/events.json` (`events`).
    #[cfg(feature = "news")]
    Events => EVENTS_ENDPOINT, Events;
    /// `/iss/history/engines/{engine}/markets/{market}/boards/{board}/securities/{secid}/dates.json` (`dates`).
    #[cfg(feature = "history")]
    HistoryDates { engine: EngineName, market: MarketName, board: BoardId, security: SecId } => history_dates_endpoint, HistoryDates;
    /// `/iss/history/engines/{engine}/markets/{market}/boards/{board}/securities/{secid}.json` (`history`).
    #[cfg(feature = "history")]
    History { engine: EngineName, market: MarketName, board: BoardId, security: SecId } => history_endpoint, History;
}

#[cfg(test)]
mod tests;
