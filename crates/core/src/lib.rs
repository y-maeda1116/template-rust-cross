//! CLI とデスクトップで共有するビジネスロジック。
//!
//! 画面や入出力に依存する処理はここに置かない。CLI (`myapp-cli`) と
//! デスクトップ (`myapp-desktop`) の両方から同じ関数を呼ぶ。

mod error;
mod greeting;

pub use error::{Error, Result};
pub use greeting::{Greeting, MAX_NAME_CHARS, greet};

/// ビルド時のパッケージバージョン。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
