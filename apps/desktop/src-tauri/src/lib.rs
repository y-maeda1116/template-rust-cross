//! デスクトップ (Tauri) のエントリポイント。
//!
//! 画面 (`WebView`) から呼ぶコマンドをここに定義する。処理の中身は `myapp-core` に置き、
//! ここでは入力の受け渡しとエラーの変換だけを行う。

use myapp_core::Greeting;

/// 画面から `invoke("greet", { name })` で呼ぶ。
///
/// エラーは利用者に見せてよい文言の文字列にして返す。
#[tauri::command]
fn greet(name: &str) -> Result<Greeting, String> {
    myapp_core::greet(name).map_err(|err| err.to_string())
}

/// アプリを起動し、ウィンドウが閉じられるまで戻らない。
///
/// # Errors
///
/// ウィンドウの生成や `WebView` の初期化に失敗したときにエラーを返す。
pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_returns_greeting() {
        assert_eq!(greet("Ferris").unwrap().message, "Hello, Ferris!");
    }

    #[test]
    fn greet_returns_message_on_error() {
        assert_eq!(greet(" ").unwrap_err(), "name must not be empty");
    }
}
