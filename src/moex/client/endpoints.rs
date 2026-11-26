use super::pagination::PaginationTracker;
use super::*;

macro_rules! paginated_endpoint {
    ($blocking_pages:ident, $async_pages:ident, $item:ty, $key:ty, $first_key:expr,
     $query_method:ident, $pages_method:ident,
     args { $($arg:ident: $ty:ty),* }, query { $($query:ident: $query_ty:ty => $append_query:ident)? },
     $variant:ident, $decode:ident) => {
        paginated_endpoint!(@impl "blocking", BlockingMoexClient, blocking, [], $blocking_pages,
            $item, $key, $first_key, $query_method, $pages_method,
            args { $($arg: $ty),* }, query { $($query: $query_ty => $append_query)? }, $variant, $decode);
        paginated_endpoint!(@impl "async", AsyncMoexClient, asynchronous, [async], $async_pages,
            $item, $key, $first_key, $query_method, $pages_method,
            args { $($arg: $ty),* }, query { $($query: $query_ty => $append_query)? }, $variant, $decode);
    };
    (@impl $feature:literal, $client:ty, $mode:ident, [$($asyncness:tt)?], $pages:ident,
     $item:ty, $key:ty, $first_key:expr, $query_method:ident, $pages_method:ident,
     args { $($arg:ident: $ty:ty),* }, query { $($query:ident: $query_ty:ty => $append_query:ident)? },
     $variant:ident, $decode:ident) => {
        #[cfg(feature = $feature)]
        /// Ленивый пагинатор по страницам ISS.
        pub struct $pages<'a> {
            client: &'a $client,
            request: TableRequest,
            $($query: $query_ty,)?
            pub(super) pagination: PaginationTracker<$key>,
        }

        #[cfg(feature = $feature)]
        impl $pages<'_> {
            /// Получить следующую страницу ISS.
            pub $($asyncness)? fn next_page(&mut self) -> Result<Option<Vec<$item>>, MoexError> {
                let Some(pagination) = self.pagination.next_page_request() else {
                    return Ok(None);
                };
                let page = await_result!($mode, Self::fetch(self.client, &self.request, $(self.$query,)? pagination))?;
                self.pagination.accept_page(&self.request.path, page, $first_key)
            }

            /// Собрать все страницы в один `Vec`.
            pub $($asyncness)? fn try_collect(mut self) -> Result<Vec<$item>, MoexError> {
                let mut items = Vec::new();
                while let Some(page) = await_result!($mode, self.next_page())? {
                    items.extend(page);
                }
                Ok(items)
            }

            /// Алиас для [`Self::try_collect`].
            pub $($asyncness)? fn all(self) -> Result<Vec<$item>, MoexError> {
                await_result!($mode, self.try_collect())
            }

            $($asyncness)? fn fetch(client: &$client, request: &TableRequest, $($query: $query_ty,)? pagination: Pagination) -> Result<Vec<$item>, MoexError> {
                await_result!($mode, client.fetch_table(request, |url| {
                    $($append_query(url, $query);)?
                    append_pagination_to_url(url, pagination);
                }, $decode))
            }
        }

        #[cfg(feature = $feature)]
        impl $client {
            /// Получить данные с единым режимом выборки страниц ISS.
            pub $($asyncness)? fn $query_method(&self, $($arg: &$ty,)* $($query: $query_ty,)? page_request: PageRequest) -> Result<Vec<$item>, MoexError> {
                let pagination = match page_request {
                    PageRequest::FirstPage => Pagination::default(),
                    PageRequest::Page(pagination) => pagination,
                    PageRequest::All { page_limit } => return await_result!($mode, self.$pages_method($($arg,)* $($query,)? page_limit).all()),
                };
                let request = paginated_endpoint!(@endpoint $variant [$($arg),*]).into();
                await_result!($mode, $pages::fetch(self, &request, $($query,)? pagination))
            }

            /// Создать ленивый пагинатор страниц ISS.
            pub fn $pages_method<'a>(&'a self, $($arg: &'a $ty,)* $($query: $query_ty,)? page_limit: NonZeroU32) -> $pages<'a> {
                $pages {
                    client: self,
                    request: paginated_endpoint!(@endpoint $variant [$($arg),*]).into(),
                    $($query,)?
                    pagination: PaginationTracker::new(page_limit),
                }
            }
        }
    };
    (@endpoint $variant:ident []) => { IssEndpoint::$variant };
    (@endpoint $variant:ident [$($arg:ident),+]) => { IssEndpoint::$variant { $($arg),+ } };
}

paginated_endpoint!(
    IndexAnalyticsPages,
    AsyncIndexAnalyticsPages,
    IndexAnalytics,
    (chrono::NaiveDate, SecId),
    |item: &IndexAnalytics| (item.trade_session_date(), item.secid().clone()),
    index_analytics_query,
    index_analytics_pages,
    args { indexid: IndexId },
    query {},
    IndexAnalytics,
    decode_index_analytics_json_with_endpoint
);
paginated_endpoint!(
    GlobalSecuritiesPages,
    AsyncGlobalSecuritiesPages,
    Security,
    SecId,
    |item: &Security| item.secid().clone(),
    global_securities_query,
    global_securities_pages,
    args {},
    query {},
    GlobalSecurities,
    decode_securities_json_with_endpoint
);
paginated_endpoint!(
    MarketSecuritiesPages,
    AsyncMarketSecuritiesPages,
    Security,
    SecId,
    |item: &Security| item.secid().clone(),
    market_securities_query,
    market_securities_pages,
    args {
        engine: EngineName,
        market: MarketName
    },
    query {},
    MarketSecurities,
    decode_securities_json_with_endpoint
);
paginated_endpoint!(
    SecuritiesPages,
    AsyncSecuritiesPages,
    Security,
    SecId,
    |item: &Security| item.secid().clone(),
    securities_query,
    securities_pages,
    args {
        engine: EngineName,
        market: MarketName,
        board: BoardId
    },
    query {},
    Securities,
    decode_securities_json_with_endpoint
);
paginated_endpoint!(
    MarketTradesPages,
    AsyncMarketTradesPages,
    Trade,
    u64,
    Trade::tradeno,
    market_trades_query,
    market_trades_pages,
    args {
        engine: EngineName,
        market: MarketName
    },
    query {},
    MarketTrades,
    decode_trades_json_with_endpoint
);
paginated_endpoint!(
    TradesPages,
    AsyncTradesPages,
    Trade,
    u64,
    Trade::tradeno,
    trades_query,
    trades_pages,
    args {
        engine: EngineName,
        market: MarketName,
        board: BoardId,
        security: SecId
    },
    query {},
    Trades,
    decode_trades_json_with_endpoint
);
paginated_endpoint!(
    SecStatsPages,
    AsyncSecStatsPages,
    SecStat,
    (SecId, BoardId),
    |item: &SecStat| (item.secid().clone(), item.boardid().clone()),
    secstats_query,
    secstats_pages,
    args {
        engine: EngineName,
        market: MarketName
    },
    query {},
    SecStats,
    decode_secstats_json_with_endpoint
);
paginated_endpoint!(
    CandlesPages, AsyncCandlesPages, Candle, chrono::NaiveDateTime, Candle::begin,
    candles_query, candles_pages,
    args { engine: EngineName, market: MarketName, board: BoardId, security: SecId }, query { query: CandleQuery => append_candle_query_to_url }, Candles, decode_candles_json_with_endpoint
);
#[cfg(feature = "news")]
paginated_endpoint!(
    SiteNewsPages,
    AsyncSiteNewsPages,
    SiteNews,
    u64,
    SiteNews::id,
    sitenews_query,
    sitenews_pages,
    args {},
    query {},
    SiteNews,
    decode_sitenews_json_with_endpoint
);
#[cfg(feature = "news")]
paginated_endpoint!(
    EventsPages,
    AsyncEventsPages,
    Event,
    u64,
    Event::id,
    events_query,
    events_pages,
    args {},
    query {},
    Events,
    decode_events_json_with_endpoint
);
#[cfg(feature = "history")]
paginated_endpoint!(
    HistoryPages, AsyncHistoryPages, HistoryRecord, chrono::NaiveDate, HistoryRecord::tradedate,
    history_query_filtered, history_pages_filtered,
    args { engine: EngineName, market: MarketName, board: BoardId, security: SecId }, query { query: HistoryQuery => append_history_query_to_url }, History, decode_history_json_with_endpoint
);
