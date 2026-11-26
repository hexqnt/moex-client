use super::*;

macro_rules! owned_scope {
    ($name:ident, $client:ty, { $($(#[$doc:meta])* $field:ident: $ty:ty $(=> $getter:ident)?),* $(,)? }) => {
        /// Владеющий контекст ISS для fluent-запросов.
        #[derive(Clone)]
        pub struct $name<'a> {
            pub(in crate::moex::client) client: &'a $client,
            $(pub(in crate::moex::client) $field: $ty,)*
        }

        impl $name<'_> {
            $(owned_scope!(@getter [$(#[$doc])*] $field: $ty $(=> $getter)?);)*
        }
    };
    (@getter [$(#[$doc:meta])*] $field:ident: $ty:ty => $getter:ident) => {
        $(#[$doc])*
        pub fn $getter(&self) -> &$ty {
            &self.$field
        }
    };
    (@getter [$($doc:tt)*] $field:ident: $ty:ty) => {};
}

// Методы контекста передают закреплённые аргументы в существующие методы клиента.
macro_rules! scope_methods {
    ($mode:ident, $asyncness:tt, $fields:tt;
        $($(#[$doc:meta])* $kind:ident $name:ident($($arg:ident: $ty:ty),*) -> $result:ty = $method:ident;)*
    ) => {
        $(scope_methods!(@$kind $mode, $asyncness, $fields,
            $(#[$doc])* $name($($arg: $ty),*) -> $result = $method);)*
    };
    (@request $mode:ident, [$($asyncness:tt)?], [$($field:ident),*],
        $(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $result:ty = $method:ident
    ) => {
        $(#[$doc])*
        pub $($asyncness)? fn $name(&self, $($arg: $ty),*) -> Result<$result, MoexError> {
            await_result!($mode, self.client.$method($(&self.$field,)* $($arg),*))
        }
    };
    (@pages $mode:ident, $asyncness:tt, [$($field:ident),*],
        $(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $result:ty = $method:ident
    ) => {
        $(#[$doc])*
        pub fn $name(&self, $($arg: $ty),*) -> $result {
            self.client.$method($(&self.$field,)* $($arg),*)
        }
    };
}

mod catalog;
mod security;

pub use catalog::*;
pub use security::*;

macro_rules! owned_index_scope {
    ($name:ident, $client:ty, $mode:ident, [$($asyncness:tt)?], $index_analytics_pages:ident) => {
        owned_scope!($name, $client, {
            /// Идентификатор индекса текущего контекста.
            indexid: IndexId => indexid,
        });
        impl<'a> $name<'a> {
            scope_methods!($mode, [$($asyncness)?], [indexid];
                /// Получить состав индекса (`analytics`) для текущего контекста.
                request analytics(page_request: PageRequest) -> Vec<IndexAnalytics> = index_analytics_query;
                /// Создать ленивый пагинатор страниц `analytics` для текущего индекса.
                pages analytics_pages(page_limit: NonZeroU32) -> $index_analytics_pages<'_> = index_analytics_pages;
            );
        }
    };
}

#[cfg(feature = "blocking")]
owned_index_scope!(
    OwnedIndexScope,
    BlockingMoexClient,
    blocking,
    [],
    IndexAnalyticsPages
);
#[cfg(feature = "async")]
owned_index_scope!(AsyncOwnedIndexScope, AsyncMoexClient, asynchronous, [async], AsyncIndexAnalyticsPages);
