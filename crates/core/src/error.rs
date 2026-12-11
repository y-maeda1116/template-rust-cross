use thiserror::Error;

/// 共通ロジックのエラー。利用者に見せてよい文言だけを持たせる。
#[derive(Debug, Error, PartialEq, Eq)]
pub enum Error {
    #[error("name must not be empty")]
    EmptyName,
    #[error("name is too long: {actual} characters (max {max})")]
    NameTooLong { actual: usize, max: usize },
}

pub type Result<T> = std::result::Result<T, Error>;
