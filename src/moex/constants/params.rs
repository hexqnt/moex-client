// Системные query-параметры ISS.
pub(in crate::moex) const ISS_META_PARAM: &str = "iss.meta";
pub(in crate::moex) const ISS_DATA_PARAM: &str = "iss.data";
pub(in crate::moex) const ISS_JSON_PARAM: &str = "iss.json";
pub(in crate::moex) const ISS_VERSION_PARAM: &str = "iss.version";
pub(in crate::moex) const ISS_ONLY_PARAM: &str = "iss.only";

// Общие query-параметры пагинации/фильтрации.
pub(in crate::moex) const FROM_PARAM: &str = "from";
pub(in crate::moex) const TILL_PARAM: &str = "till";
pub(in crate::moex) const INTERVAL_PARAM: &str = "interval";
pub(in crate::moex) const START_PARAM: &str = "start";
pub(in crate::moex) const LIMIT_PARAM: &str = "limit";
pub(in crate::moex) const NON_JSON_BODY_PREFIX_CHARS: usize = 180;
