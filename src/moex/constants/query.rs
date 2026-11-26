//! Параметры транспортных запросов и фиксированные наборы колонок ISS.

#[cfg(any(feature = "async", feature = "blocking"))]
use super::ISS_ONLY_PARAM;

// Описание выборки хранит имя таблицы вместе с её колонками, сохраняя порядок query-пар.
macro_rules! table_selections {
    ($($(#[$attr:meta])* $selection:ident $(($mode:ident))? {
        $first:ident $(: $first_columns:literal)? $(, $rest:ident : $columns:literal)* $(,)?
    };)*) => {
        #[derive(Clone, Copy)]
        pub(in crate::moex) enum TableSelection {
            $($(#[$attr])* $selection,)*
        }

        impl TableSelection {
            pub(in crate::moex) fn name(self) -> &'static str {
                match self {
                    $($(#[$attr])* Self::$selection => table_selections!(@name $first $(, $rest)*),)*
                }
            }

            #[cfg(any(feature = "async", feature = "blocking"))]
            pub(in crate::moex) fn parameters(self) -> &'static [(&'static str, &'static str)] {
                match self {
                    $($(#[$attr])* Self::$selection => table_selections!(@parameters
                        [$($mode)?] $first $(: $first_columns)? $(, $rest: $columns)*),)*
                }
            }
        }
    };
    (@name $first:ident $(, $rest:ident)*) => {
        concat!(stringify!($first) $(, ",", stringify!($rest))*)
    };
    (@parameters [unfiltered] $table:ident) => { &[] };
    (@parameters [] $first:ident $(: $first_columns:literal)? $(, $rest:ident: $columns:literal)*) => {
        &[
            (ISS_ONLY_PARAM, table_selections!(@name $first $(, $rest)*)),
            $((concat!(stringify!($first), ".columns"), $first_columns),)?
            $((concat!(stringify!($rest), ".columns"), $columns),)*
        ]
    };
}

table_selections! {
    Indices { indices: "indexid,shortname,from,till" };
    Analytics { analytics: "indexid,tradedate,ticker,shortnames,secids,weight,tradingsession,trade_session_date" };
    Turnovers { turnovers: "NAME,ID,VALTODAY,VALTODAY_USD,NUMTRADES,UPDATETIME,TITLE" };
    Engines { engines: "id,name,title" };
    Markets { markets: "id,NAME,title" };
    Boards { boards: "id,board_group_id,boardid,title,is_traded" };
    SecurityBoards { boards: "engine,market,boardid,is_primary" };
    Securities { securities: "SECID,SHORTNAME,SECNAME,STATUS" };
    Snapshots {
        securities: "SECID,LOTSIZE",
        marketdata: "SECID,LAST",
    };
    Orderbook { orderbook: "BUYSELL,PRICE,QUANTITY" };
    Candles { candles: "begin,end,open,close,high,low,value,volume" };
    Trades { trades: "TRADENO,TRADETIME,PRICE,QUANTITY,VALUE" };
    SecStats { secstats: "SECID,BOARDID,VOLTODAY,VALTODAY,HIGHBID,LOWOFFER,LASTOFFER,LASTBID,OPEN,LOW,HIGH,LAST,NUMTRADES,WAPRICE" };
    // Типизированный запрос не отправляет iss.only для этого endpoint-а.
    CandleBorders(unfiltered) { borders };
    #[cfg(feature = "news")]
    SiteNews { sitenews: "id,tag,title,published_at,modified_at" };
    #[cfg(feature = "news")]
    Events { events: "id,tag,title,from,modified_at" };
    #[cfg(feature = "history")]
    HistoryDates { dates };
    #[cfg(feature = "history")]
    History { history: "BOARDID,TRADEDATE,SECID,NUMTRADES,VALUE,OPEN,LOW,HIGH,CLOSE,VOLUME,DURATION,YIELD" };
}
