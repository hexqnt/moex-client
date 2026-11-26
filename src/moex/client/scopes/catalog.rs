use super::*;

macro_rules! owned_engine_scope {
    ($name:ident, $client:ty, $mode:ident, [$($asyncness:tt)?], $owned_market_scope:ident) => {
        owned_scope!($name, $client, {
            /// Имя торгового движка текущего контекста.
            engine: EngineName => engine,
        });
        impl<'a> $name<'a> {
            scope_methods!($mode, [$($asyncness)?], [engine];
                /// Получить доступные рынки (`markets`) для текущего движка.
                request markets() -> Vec<Market> = markets;
                /// Получить обороты (`turnovers`) для текущего движка.
                request turnovers() -> Vec<Turnover> = engine_turnovers;
            );

            /// Зафиксировать рынок внутри текущего `engine`.
            pub fn market<M>(self, market: M) -> Result<$owned_market_scope<'a>, ParseMarketNameError>
            where
                M: TryInto<MarketName>,
                M::Error: Into<ParseMarketNameError>,
            {
                let market = market.try_into().map_err(Into::into)?;
                Ok($owned_market_scope {
                    client: self.client,
                    engine: self.engine,
                    market,
                })
            }

            /// Сокращение для часто используемого рынка `shares`.
            pub fn shares(self) -> Result<$owned_market_scope<'a>, ParseMarketNameError> {
                self.market("shares")
            }
        }
    };
}

#[cfg(feature = "blocking")]
owned_engine_scope!(
    OwnedEngineScope,
    BlockingMoexClient,
    blocking,
    [],
    OwnedMarketScope
);
#[cfg(feature = "async")]
owned_engine_scope!(AsyncOwnedEngineScope, AsyncMoexClient, asynchronous, [async], AsyncOwnedMarketScope);

macro_rules! owned_market_scope {
    ($name:ident, $client:ty, $mode:ident, [$($asyncness:tt)?], $market_securities_pages:ident, $market_trades_pages:ident, $sec_stats_pages:ident, $owned_market_security_scope:ident, $owned_board_scope:ident) => {
        owned_scope!($name, $client, {
            /// Имя торгового движка текущего контекста.
            engine: EngineName => engine,
            /// Имя рынка текущего контекста.
            market: MarketName => market,
        });
        impl<'a> $name<'a> {
            scope_methods!($mode, [$($asyncness)?], [engine, market];
                /// Получить режимы торгов (`boards`) для текущего рынка.
                request boards() -> Vec<Board> = boards;
                /// Получить инструменты (`securities`) на уровне текущего рынка.
                request securities(page_request: PageRequest) -> Vec<Security> = market_securities_query;
                /// Создать ленивый пагинатор страниц `securities` на уровне рынка.
                pages securities_pages(page_limit: NonZeroU32) -> $market_securities_pages<'_> = market_securities_pages;
                /// Получить стакан на уровне рынка (`orderbook`) для текущего рынка.
                request orderbook() -> Vec<OrderbookLevel> = market_orderbook;
                /// Получить сделки на уровне рынка (`trades`) для текущего рынка.
                request trades(page_request: PageRequest) -> Vec<Trade> = market_trades_query;
                /// Создать ленивый пагинатор страниц `trades` на уровне рынка.
                pages trades_pages(page_limit: NonZeroU32) -> $market_trades_pages<'_> = market_trades_pages;
                /// Получить `secstats` для текущего рынка.
                request secstats(page_request: PageRequest) -> Vec<SecStat> = secstats_query;
                /// Создать ленивый пагинатор страниц `secstats`.
                pages secstats_pages(page_limit: NonZeroU32) -> $sec_stats_pages<'_> = secstats_pages;
                /// Получить доступные границы свечей (`candleborders`) по инструменту.
                request candle_borders(security: &SecId) -> Vec<CandleBorder> = candle_borders;
            );

            /// Зафиксировать инструмент в рамках текущего `engine/market`.
            pub fn security<S>(
                self,
                security: S,
            ) -> Result<$owned_market_security_scope<'a>, ParseSecIdError>
            where
                S: TryInto<SecId>,
                S::Error: Into<ParseSecIdError>,
            {
                let security = security.try_into().map_err(Into::into)?;
                Ok($owned_market_security_scope {
                    client: self.client,
                    engine: self.engine,
                    market: self.market,
                    security,
                })
            }

            /// Зафиксировать `board` внутри текущего `engine/market`.
            pub fn board<B>(self, board: B) -> Result<$owned_board_scope<'a>, ParseBoardIdError>
            where
                B: TryInto<BoardId>,
                B::Error: Into<ParseBoardIdError>,
            {
                let board = board.try_into().map_err(Into::into)?;
                Ok($owned_board_scope {
                    client: self.client,
                    engine: self.engine,
                    market: self.market,
                    board,
                })
            }
        }
    };
}

#[cfg(feature = "blocking")]
owned_market_scope!(
    OwnedMarketScope,
    BlockingMoexClient,
    blocking,
    [],
    MarketSecuritiesPages,
    MarketTradesPages,
    SecStatsPages,
    OwnedMarketSecurityScope,
    OwnedBoardScope
);
#[cfg(feature = "async")]
owned_market_scope!(AsyncOwnedMarketScope, AsyncMoexClient, asynchronous, [async], AsyncMarketSecuritiesPages, AsyncMarketTradesPages, AsyncSecStatsPages, AsyncOwnedMarketSecurityScope, AsyncOwnedBoardScope);

macro_rules! owned_board_scope {
    ($name:ident, $client:ty, $mode:ident, [$($asyncness:tt)?], $securities_pages:ident, $owned_security_scope:ident) => {
        owned_scope!($name, $client, {
            /// Имя торгового движка текущего контекста.
            engine: EngineName => engine,
            /// Имя рынка текущего контекста.
            market: MarketName => market,
            /// Идентификатор режима торгов текущего контекста.
            board: BoardId => board,
        });
        impl<'a> $name<'a> {
            scope_methods!($mode, [$($asyncness)?], [engine, market, board];
                /// Получить инструменты (`securities`) для текущего контекста.
                request securities(page_request: PageRequest) -> Vec<Security> = securities_query;
                /// Создать ленивый пагинатор страниц `securities` для текущего контекста.
                pages securities_pages(page_limit: NonZeroU32) -> $securities_pages<'_> = securities_pages;
                /// Получить снимки инструментов (`LOTSIZE` и `LAST`) для текущего контекста.
                request snapshots() -> Vec<SecuritySnapshot> = board_snapshots;
            );

            /// Зафиксировать инструмент в рамках текущего `engine/market/board`.
            pub fn security<S>(self, security: S) -> Result<$owned_security_scope<'a>, ParseSecIdError>
            where
                S: TryInto<SecId>,
                S::Error: Into<ParseSecIdError>,
            {
                let security = security.try_into().map_err(Into::into)?;
                Ok($owned_security_scope {
                    client: self.client,
                    engine: self.engine,
                    market: self.market,
                    board: self.board,
                    security,
                })
            }
        }
    };
}

#[cfg(feature = "blocking")]
owned_board_scope!(
    OwnedBoardScope,
    BlockingMoexClient,
    blocking,
    [],
    SecuritiesPages,
    OwnedSecurityScope
);
#[cfg(feature = "async")]
owned_board_scope!(AsyncOwnedBoardScope, AsyncMoexClient, asynchronous, [async], AsyncSecuritiesPages, AsyncOwnedSecurityScope);
