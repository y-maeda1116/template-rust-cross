# template-rust-cross — プロジェクトルール

Rust の CLI とデスクトップアプリ (Tauri 2) のテンプレート。

## 構成の決まり

- 処理の中身は `crates/core` に置く。入出力や画面に依存させない
- `crates/cli` と `apps/desktop/src-tauri` は入口だけ (引数・画面との受け渡しとエラーの変換)
- 依存のバージョンはルートの `Cargo.toml` の `[workspace.dependencies]` で一元管理する

## コードの決まり

- `unsafe` は禁止 (`unsafe_code = "forbid"`)
- 本体コードで `unwrap` / `expect` / `panic!` を使わない。`Result` で返す (テストでは可)
- ライブラリのエラーは `thiserror`、バイナリの入口では `anyhow`
- ログは `tracing` で標準エラーへ。標準出力はコマンドの結果だけに使う
- 画面に入力値を表示するときは `textContent` を使い、`innerHTML` は使わない
- 画面に OS の機能を許可するときは `capabilities/` に必要な権限だけを足す

## 変更したら実行する

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

デスクトップを変えたとき (WebKitGTK などが無い環境ではビルドできないため、CI で確認する):

```bash
cd apps/desktop && npm run typecheck && npm run build
cargo clippy -p myapp-desktop --all-targets -- -D warnings
```

- 依存を足したら `Cargo.lock` / `package-lock.json` もコミットする
- 新しい依存のライセンスが `deny.toml` の許可リストに無いと Security が失敗する。内容を確かめてから足す

## GitHub Actions

- `uses:` はコミット SHA でピン留めする (CI の Workflow Lint が検査する)
- 共通ワークフロー（`reusable-*.yml`）は security-base のものをタグの SHA で固定して呼ぶ。新しい版が出ると Dependabot が PR を出す
- `scripts/apply-security.sh`・`CODEOWNERS` は security-base から同期される。直すときは security-base 側を直す

## コミット規約

Conventional Commits (`feat:` / `fix:` / `refactor:` / `test:` / `docs:` / `chore:` / `ci:`)。
