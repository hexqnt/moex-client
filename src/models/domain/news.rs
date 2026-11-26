//! Новости и события MOEX.

use chrono::NaiveDateTime;

use super::super::errors::{ParseEventError, ParseSiteNewsError};
use super::super::helpers::{non_empty_text, positive_integer};

macro_rules! news_entries {
    ($($(#[$doc:meta])* $model:ident, $row:ident, $error:ident,
        $(#[$date_doc:meta])* $date:ident: $date_ty:ty;)*) => {
        $(
            $(#[$doc])*
            #[derive(Debug, Clone, PartialEq, Eq)]
            pub struct $model {
                id: u64,
                tag: Box<str>,
                title: Box<str>,
                $date: $date_ty,
                modified_at: NaiveDateTime,
            }

            impl $model {
                /// Построить запись из wire-значений ISS.
                pub fn try_new(
                    id: i64,
                    tag: String,
                    title: String,
                    $date: $date_ty,
                    modified_at: NaiveDateTime,
                ) -> Result<Self, $error> {
                    let id = positive_integer(id, $error::NonPositiveId, $error::IdOutOfRange)?;
                    let tag = non_empty_text(tag, $error::EmptyTag)?;
                    let title = non_empty_text(title, $error::EmptyTitle)?;
                    Ok(Self { id, tag, title, $date, modified_at })
                }

                /// Идентификатор записи (`id`).
                pub fn id(&self) -> u64 {
                    self.id
                }

                /// Тег записи (`tag`).
                pub fn tag(&self) -> &str {
                    &self.tag
                }

                /// Заголовок записи (`title`).
                pub fn title(&self) -> &str {
                    &self.title
                }

                $(#[$date_doc])*
                pub fn $date(&self) -> $date_ty {
                    self.$date
                }

                /// Время изменения (`modified_at`).
                pub fn modified_at(&self) -> NaiveDateTime {
                    self.modified_at
                }
            }

            tuple_row_conversion!($row => $model, $error; 0, 1, 2, 3, 4);
        )*
    };
}

news_entries! {
    /// Новость MOEX ISS (`sitenews`).
    SiteNews, SiteNewsRow, ParseSiteNewsError,
    /// Время публикации (`published_at`).
    published_at: NaiveDateTime;

    /// Событие MOEX ISS (`events`).
    Event, EventRow, ParseEventError,
    /// Время начала/актуальности события (`from`), если задано.
    from: Option<NaiveDateTime>;
}
