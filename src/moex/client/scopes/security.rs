use super::*;

macro_rules! owned_market_security_scope {
    ($name:ident, $client:ty, $mode:ident, [$($asyncness:tt)?]) => {
        owned_scope!($name, $client, {
            /// Имя торгового движка текущего контекста.
            engine: EngineName => engine,
            /// Имя рынка текущего контекста.
            market: MarketName => market,
            /// Идентификатор инструмента текущего контекста.
            security: SecId => security,
        });
        impl<'a> $name<'a> {
            scope_methods!($mode, [$($asyncness)?], [engine, market, security];
                /// Получить карточку текущего инструмента на уровне рынка.
                request info() -> Option<Security> = market_security_info;
                /// Получить доступные границы свечей (`candleborders`) по текущему инструменту.
                request candle_borders() -> Vec<CandleBorder> = candle_borders;
            );
        }
    };
}

#[cfg(feature = "blocking")]
owned_market_security_scope!(OwnedMarketSecurityScope, BlockingMoexClient, blocking, []);
#[cfg(feature = "async")]
owned_market_security_scope!(AsyncOwnedMarketSecurityScope, AsyncMoexClient, asynchronous, [async]);

macro_rules! owned_security_resource_scope {
    ($name:ident, $client:ty, $mode:ident, [$($asyncness:tt)?]) => {
        owned_scope!($name, $client, {
            /// Идентификатор инструмента текущего контекста.
            security: SecId => secid,
        });
        impl<'a> $name<'a> {
            scope_methods!($mode, [$($asyncness)?], [security];
                /// Получить карточку текущего инструмента.
                request info() -> Option<Security> = security_info;
                /// Получить режимы торгов (`boards`) для текущего инструмента.
                request boards() -> Vec<SecurityBoard> = security_boards;
            );
        }
    };
}

#[cfg(feature = "blocking")]
owned_security_resource_scope!(OwnedSecurityResourceScope, BlockingMoexClient, blocking, []);
#[cfg(feature = "async")]
owned_security_resource_scope!(AsyncOwnedSecurityResourceScope, AsyncMoexClient, asynchronous, [async]);

macro_rules! owned_security_scope {
    ($name:ident, $client:ty, $mode:ident, [$($asyncness:tt)?], $trades_pages:ident, $history_pages:ident, $candles_pages:ident) => {
        owned_scope!($name, $client, {
            engine: EngineName,
            market: MarketName,
            board: BoardId,
            /// Идентификатор инструмента текущего контекста.
            security: SecId => security,
        });
        impl<'a> $name<'a> {
            scope_methods!($mode, [$($asyncness)?], [engine, market, board, security];
                /// Получить стакан (`orderbook`) по текущему инструменту.
                request orderbook() -> Vec<OrderbookLevel> = orderbook;
                #[cfg(feature = "history")]
                /// Получить диапазон доступных исторических дат по текущему инструменту.
                request history_dates() -> Option<HistoryDates> = history_dates;
                #[cfg(feature = "history")]
                /// Получить исторические данные (`history`) по текущему инструменту.
                request history(page_request: PageRequest) -> Vec<HistoryRecord> = history_query;
                #[cfg(feature = "history")]
                /// Получить отфильтрованные по датам исторические данные по текущему инструменту.
                request history_filtered(query: HistoryQuery, page_request: PageRequest) -> Vec<HistoryRecord> = history_query_filtered;
                #[cfg(feature = "history")]
                /// Создать ленивый пагинатор страниц `history` по текущему инструменту.
                pages history_pages(page_limit: NonZeroU32) -> $history_pages<'_> = history_pages;
                #[cfg(feature = "history")]
                /// Создать пагинатор отфильтрованных страниц `history` по текущему инструменту.
                pages history_pages_filtered(query: HistoryQuery, page_limit: NonZeroU32) -> $history_pages<'_> = history_pages_filtered;
                /// Получить сделки (`trades`) по текущему инструменту.
                request trades(page_request: PageRequest) -> Vec<Trade> = trades_query;
                /// Создать ленивый пагинатор страниц `trades` по текущему инструменту.
                pages trades_pages(page_limit: NonZeroU32) -> $trades_pages<'_> = trades_pages;
                /// Получить свечи (`candles`) по текущему инструменту.
                request candles(query: CandleQuery, page_request: PageRequest) -> Vec<Candle> = candles_query;
                /// Создать ленивый пагинатор страниц `candles` по текущему инструменту.
                pages candles_pages(query: CandleQuery, page_limit: NonZeroU32) -> $candles_pages<'_> = candles_pages;
            );
        }
    };
}

#[cfg(feature = "blocking")]
owned_security_scope!(
    OwnedSecurityScope,
    BlockingMoexClient,
    blocking,
    [],
    TradesPages,
    HistoryPages,
    CandlesPages
);
#[cfg(feature = "async")]
owned_security_scope!(AsyncOwnedSecurityScope, AsyncMoexClient, asynchronous, [async], AsyncTradesPages, AsyncHistoryPages, AsyncCandlesPages);

#[cfg(feature = "blocking")]
impl OwnedSecurityScope<'_> {
    /// Получить доступные границы свечей (`candleborders`) по текущему инструменту.
    pub fn candle_borders(&self) -> Result<Vec<CandleBorder>, MoexError> {
        self.client
            .candle_borders(&self.engine, &self.market, &self.security)
    }
}
