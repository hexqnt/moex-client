//! Каталог движков, рынков, режимов торгов и инструментов MOEX.

use super::super::errors::{
    ParseBoardError, ParseEngineError, ParseMarketError, ParseSecurityBoardError,
    ParseSecurityError, ParseSecuritySnapshotError,
};
use super::super::helpers::{non_empty_text, non_negative_u32, positive_integer, wire_bool};
use super::super::identifiers::{BoardId, EngineId, EngineName, MarketId, MarketName, SecId};

macro_rules! catalog_entries {
    ($($(#[$doc:meta])* $model:ident, $id:ident, $name:ident, $row:ident, $error:ident;)*) => {
        $(
            $(#[$doc])*
            #[derive(Debug, Clone, PartialEq, Eq)]
            pub struct $model {
                id: $id,
                name: $name,
                title: Box<str>,
            }

            impl $model {
                /// Построить запись каталога из wire-значений ISS.
                pub fn try_new(id: i64, name: String, title: String) -> Result<Self, $error> {
                    let id = $id(positive_integer(id, $error::NonPositiveId, $error::IdOutOfRange)?);
                    let name = $name::try_from(name)?;
                    let title = non_empty_text(title, $error::EmptyTitle)?;
                    Ok(Self { id, name, title })
                }

                /// Числовой идентификатор.
                pub fn id(&self) -> $id {
                    self.id
                }

                /// Короткое имя, используемое в URL ISS.
                pub fn name(&self) -> &$name {
                    &self.name
                }

                /// Человекочитаемое название.
                pub fn title(&self) -> &str {
                    &self.title
                }
            }

            tuple_row_conversion!($row => $model, $error; 0, 1, 2);
        )*
    };
}

catalog_entries! {
    /// Торговый движок MOEX (`engines`).
    Engine, EngineId, EngineName, EngineRow, ParseEngineError;
    /// Рынок MOEX (`markets`).
    Market, MarketId, MarketName, MarketRow, ParseMarketError;
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Режим торгов MOEX (`boards`).
pub struct Board {
    id: u32,
    board_group_id: u32,
    boardid: BoardId,
    title: Box<str>,
    is_traded: bool,
}

impl Board {
    /// Построить режим торгов из wire-значений ISS с валидацией инвариантов.
    pub fn try_new(
        id: i64,
        board_group_id: i64,
        boardid: String,
        title: String,
        is_traded: i64,
    ) -> Result<Self, ParseBoardError> {
        let id = positive_integer(
            id,
            ParseBoardError::NonPositiveId,
            ParseBoardError::IdOutOfRange,
        )?;

        let board_group_id = non_negative_u32(
            board_group_id,
            ParseBoardError::NegativeBoardGroupId,
            ParseBoardError::BoardGroupIdOutOfRange,
        )?;

        let boardid = BoardId::try_from(boardid)?;

        let title = non_empty_text(title, ParseBoardError::EmptyTitle)?;

        let is_traded = wire_bool(is_traded, ParseBoardError::InvalidIsTraded)?;

        Ok(Self {
            id,
            board_group_id,
            boardid,
            title,
            is_traded,
        })
    }

    /// Числовой идентификатор режима торгов.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Идентификатор группы board.
    pub fn board_group_id(&self) -> u32 {
        self.board_group_id
    }

    /// Символьный идентификатор режима торгов (`boardid`).
    pub fn boardid(&self) -> &BoardId {
        &self.boardid
    }

    /// Человекочитаемое название режима торгов.
    pub fn title(&self) -> &str {
        self.title.as_ref()
    }

    /// Признак, что режим предназначен для торгов (`1` в ISS).
    pub fn is_traded(&self) -> bool {
        self.is_traded
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// Режим торгов инструмента из `securities/{secid}` таблицы `boards`.
pub struct SecurityBoard {
    engine: EngineName,
    market: MarketName,
    boardid: BoardId,
    is_primary: bool,
}

impl SecurityBoard {
    /// Построить режим торгов инструмента из wire-значений ISS.
    pub fn try_new(
        engine: String,
        market: String,
        boardid: String,
        is_primary: i64,
    ) -> Result<Self, ParseSecurityBoardError> {
        let engine = EngineName::try_from(engine)?;
        let market = MarketName::try_from(market)?;
        let boardid = BoardId::try_from(boardid)?;
        let is_primary = wire_bool(is_primary, ParseSecurityBoardError::InvalidIsPrimary)?;

        Ok(Self {
            engine,
            market,
            boardid,
            is_primary,
        })
    }

    /// Имя движка из ответа ISS (`engine`).
    pub fn engine(&self) -> &EngineName {
        &self.engine
    }

    /// Имя рынка из ответа ISS (`market`).
    pub fn market(&self) -> &MarketName {
        &self.market
    }

    /// Идентификатор режима торгов из ответа ISS (`boardid`).
    pub fn boardid(&self) -> &BoardId {
        &self.boardid
    }

    /// Признак первичного режима (`is_primary`).
    pub fn is_primary(&self) -> bool {
        self.is_primary
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Инструмент MOEX (`securities`).
pub struct Security {
    secid: SecId,
    shortname: Box<str>,
    secname: Box<str>,
    status: Box<str>,
}

impl Security {
    /// Построить инструмент из wire-значений ISS с валидацией инвариантов.
    pub fn try_new(
        secid: String,
        shortname: String,
        secname: String,
        status: String,
    ) -> Result<Self, ParseSecurityError> {
        let secid = SecId::try_from(secid)?;

        let shortname = non_empty_text(shortname, ParseSecurityError::EmptyShortname)?;

        let secname = non_empty_text(secname, ParseSecurityError::EmptySecname)?;

        let status = non_empty_text(status, ParseSecurityError::EmptyStatus)?;

        Ok(Self {
            secid,
            shortname,
            secname,
            status,
        })
    }

    /// Идентификатор инструмента (`secid`).
    pub fn secid(&self) -> &SecId {
        &self.secid
    }

    /// Краткое имя инструмента.
    pub fn shortname(&self) -> &str {
        self.shortname.as_ref()
    }

    /// Полное имя инструмента.
    pub fn secname(&self) -> &str {
        self.secname.as_ref()
    }

    /// Текущий статус инструмента в ISS.
    pub fn status(&self) -> &str {
        self.status.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq)]
/// Снимок инструмента с полями `LOTSIZE` и `LAST`.
pub struct SecuritySnapshot {
    secid: SecId,
    lot_size: Option<u32>,
    last: SnapshotLast,
}

impl SecuritySnapshot {
    /// Построить снимок инструмента из wire-значений ISS.
    pub fn try_new(
        secid: String,
        lot_size: Option<i64>,
        last: Option<f64>,
    ) -> Result<Self, ParseSecuritySnapshotError> {
        let secid = SecId::try_from(secid).map_err(ParseSecuritySnapshotError::InvalidSecId)?;
        let lot_size = Self::parse_lot_size(lot_size)?;
        Ok(Self::from_parts(secid, lot_size, last.try_into()?))
    }

    pub(crate) fn parse_lot_size(
        lot_size: Option<i64>,
    ) -> Result<Option<u32>, ParseSecuritySnapshotError> {
        lot_size
            .map(|raw| {
                non_negative_u32(
                    raw,
                    ParseSecuritySnapshotError::NegativeLotSize,
                    ParseSecuritySnapshotError::LotSizeOutOfRange,
                )
            })
            .transpose()
    }

    pub(crate) fn from_parts(secid: SecId, lot_size: Option<u32>, last: SnapshotLast) -> Self {
        Self {
            secid,
            lot_size,
            last,
        }
    }

    /// Идентификатор инструмента (`secid`).
    pub fn secid(&self) -> &SecId {
        &self.secid
    }

    /// Размер лота (`LOTSIZE`), если поле присутствует в ISS.
    pub fn lot_size(&self) -> Option<u32> {
        self.lot_size
    }

    /// Последняя цена (`LAST`), если поле присутствует в ISS.
    pub fn last(&self) -> Option<f64> {
        self.last.0
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct SnapshotLast(Option<f64>);

impl TryFrom<Option<f64>> for SnapshotLast {
    type Error = ParseSecuritySnapshotError;

    fn try_from(last: Option<f64>) -> Result<Self, Self::Error> {
        if let Some(last) = last
            && !last.is_finite()
        {
            return Err(ParseSecuritySnapshotError::NonFiniteLast(last));
        }
        Ok(Self(last))
    }
}

impl std::fmt::Debug for SnapshotLast {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

tuple_row_conversion!(BoardRow => Board, ParseBoardError; 0, 1, 2, 3, 4);

tuple_row_conversion!(SecurityRow => Security, ParseSecurityError; 0, 1, 2, 3);

tuple_row_conversion!(SecurityBoardRow => SecurityBoard, ParseSecurityBoardError; 0, 1, 2, 3);
