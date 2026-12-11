# Rust CLI + Desktop Template

Rust で CLI とデスクトップアプリ (Tauri) を作るためのテンプレートです。処理の中身を共通のクレートに置き、CLI とデスクトップの両方から呼びます。

[template-go-cross](https://github.com/y-maeda1116/template-go-cross) の Rust 版で、セキュリティ検査は [security-base](https://github.com/y-maeda1116/security-base) の再利用ワークフローを使います。

## 特徴

- **2 つの入口:** CLI (clap) とデスクトップ (Tauri 2 + TypeScript / Vite)
- **共通ロジック:** `crates/core` を CLI とデスクトップで共有
- **小さく軽い配布物:** GC を持たず、リリースビルドは LTO と strip を有効にしています (CLI は約 1.3 MB)
- **厳しめの静的検査:** `unsafe` 禁止、clippy pedantic、本体コードでの `unwrap` / `expect` / `panic` を警告
- **セキュリティ検査:** cargo-deny (脆弱性・取得元・ライセンス)、Trivy、Gitleaks、CodeQL、OpenSSF Scorecard
- **CI:** Windows / macOS / Linux でテストとビルド（macOS は PR では動かさず、main への push・週 1 回・手動で確認）

## 構成

```
.
├── crates/
│   ├── core/                 # 共通ロジック (CLI とデスクトップで共有)
│   └── cli/                  # CLI のエントリポイント (バイナリ名: myapp)
├── apps/
│   └── desktop/              # デスクトップアプリ
│       ├── src/              # 画面 (TypeScript)
│       ├── index.html
│       └── src-tauri/        # Tauri (Rust)
│           ├── src/lib.rs    # 画面から呼ぶコマンド
│           ├── capabilities/ # ウィンドウに許可する権限
│           └── tauri.conf.json
├── .github/workflows/
│   ├── ci.yml                # fmt / clippy / doc (Linux) + test / CLI ビルド (3 OS) + ワークフロー検査
│   ├── desktop.yml           # デスクトップの検査とビルド (3 OS)
│   ├── security.yml          # → security-base (cargo-deny, Trivy, Gitleaks)。週次でも実行
│   ├── codeql.yml            # CodeQL (Rust / TypeScript)
│   └── scorecard.yml         # OpenSSF Scorecard
├── Cargo.toml                # ワークスペース (依存・lint・リリース設定を一元管理)
├── rust-toolchain.toml       # コンパイラのバージョン固定
└── deny.toml                 # cargo-deny の設定 (許可するライセンスなど)
```

## 必要なもの

- Rust ([rustup](https://rustup.rs/))。バージョンは `rust-toolchain.toml` に従って自動で入ります
- デスクトップを作る場合
  - Node.js 24 以上
  - OS ごとの前提 ([Tauri の Prerequisites](https://tauri.app/start/prerequisites/))
    - Windows: WebView2 (Windows 11 は標準搭載) と Microsoft C++ Build Tools
    - macOS: Xcode Command Line Tools
    - Linux: WebKitGTK 4.1 など (`desktop.yml` の apt のパッケージを参照)

CLI だけなら Rust のみで動きます。

## 使い方

### CLI

```bash
cargo run -- hello Ferris          # Hello, Ferris!
cargo run -- hello Ferris --json   # {"name":"Ferris","message":"Hello, Ferris!"}
cargo run -- -v hello Ferris       # ログを詳しく出す (標準エラーに出力)

cargo build --release              # target/release/myapp
```

エラーのときは標準エラーにメッセージを出し、終了コード 1 で終わります。

### デスクトップ

```bash
cd apps/desktop
npm ci
npm run tauri dev      # 開発 (画面の変更は即時反映)
npm run tauri build    # 配布物を target/release/bundle/ に作る
```

### 検査

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# デスクトップ (先に apps/desktop で npm run build が必要)
cargo clippy -p myapp-desktop --all-targets -- -D warnings
cargo test -p myapp-desktop

# 依存の検査 (cargo install cargo-deny が必要)
cargo deny check
```

ワークスペースの既定の対象は `crates/core` と `crates/cli` だけです。デスクトップは Linux でシステムライブラリが要るため、`-p myapp-desktop` で明示します。

## このテンプレートから作ったら

1. 名前を置き換える
   - `myapp` / `MyApp` (クレート名、バイナリ名、`tauri.conf.json` の `productName`)
   - `com.example.myapp` (`tauri.conf.json` の `identifier`。配布後は変えられないので最初に決める)
2. アイコンを差し替える: `cd apps/desktop && npm run tauri icon path/to/icon.png`
3. `SECURITY.md` の報告フォームの URL をリポジトリ名に合わせる
4. CLI だけでよい場合は `apps/desktop/` と `desktop.yml` を削除し、`Cargo.toml` の `members` から外す

## 機能の足し方

1. 処理を `crates/core` に書き、テストを付ける
2. CLI から使う: `crates/cli/src/main.rs` の `Command` にサブコマンドを足す
3. デスクトップから使う: `apps/desktop/src-tauri/src/lib.rs` に `#[tauri::command]` を足して `generate_handler!` に登録し、画面から `invoke()` で呼ぶ

ファイルの読み書きやダイアログなど OS の機能を画面から使うときは、Tauri のプラグインを足して `capabilities/default.json` に必要な権限だけを追加します。

## 配布するときの署名

CI のビルドは署名していません。利用者に配布する場合は、OS ごとに署名が必要です。

- **Windows:** コード署名証明書で署名します。署名が無いと SmartScreen の警告が出ます
- **macOS:** Apple Developer Program に登録し、署名と公証 (notarization) を行います。公証が無いと Gatekeeper に止められます

手順は [Tauri の Distribute](https://tauri.app/distribute/) を参照してください。証明書やパスワードは GitHub Actions の Secrets に置き、リポジトリには入れません。

## ライセンス

MIT
