use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// 名前として受け付ける最大文字数。
pub const MAX_NAME_CHARS: usize = 64;

/// あいさつの結果。デスクトップでは JSON にして画面へ返す。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Greeting {
    pub name: String,
    pub message: String,
}

/// 名前を検証してあいさつを作る。
///
/// 前後の空白は取り除く。
///
/// # Errors
///
/// 名前が空のとき、または [`MAX_NAME_CHARS`] 文字を超えるときにエラーを返す。
pub fn greet(name: &str) -> Result<Greeting> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::EmptyName);
    }
    let actual = name.chars().count();
    if actual > MAX_NAME_CHARS {
        return Err(Error::NameTooLong {
            actual,
            max: MAX_NAME_CHARS,
        });
    }
    Ok(Greeting {
        name: name.to_owned(),
        message: format!("Hello, {name}!"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_with_trimmed_name() {
        let greeting = greet("  Ferris ").unwrap();
        assert_eq!(greeting.name, "Ferris");
        assert_eq!(greeting.message, "Hello, Ferris!");
    }

    #[test]
    fn rejects_empty_name() {
        assert_eq!(greet("   "), Err(Error::EmptyName));
    }

    #[test]
    fn counts_characters_not_bytes() {
        let name = "あ".repeat(MAX_NAME_CHARS);
        assert!(greet(&name).is_ok());

        let too_long = "あ".repeat(MAX_NAME_CHARS + 1);
        assert_eq!(
            greet(&too_long),
            Err(Error::NameTooLong {
                actual: MAX_NAME_CHARS + 1,
                max: MAX_NAME_CHARS,
            })
        );
    }

    #[test]
    fn serializes_to_json() {
        let json = serde_json::to_string(&greet("Ferris").unwrap()).unwrap();
        assert_eq!(json, r#"{"name":"Ferris","message":"Hello, Ferris!"}"#);
    }
}
