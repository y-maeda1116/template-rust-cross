//! コマンドラインのエントリポイント。処理の中身は `myapp-core` に置く。

use std::io::{self, Write};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(name = "myapp", version, about = "Rust CLI + Desktop template")]
struct Cli {
    /// ログを詳しく出す (-v: info, -vv: debug)。`MYAPP_LOG` でも指定できる
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    verbose: u8,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// あいさつを表示する
    Hello {
        /// あいさつする相手の名前
        name: String,
        /// JSON で出力する
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_logging(cli.verbose);

    match run(&cli, &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            // エラー時は 0 以外で終了し、スクリプトから失敗を検知できるようにする
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli, out: &mut impl Write) -> Result<()> {
    match &cli.command {
        Command::Hello { name, json } => {
            tracing::debug!(%name, "greeting");
            let greeting = myapp_core::greet(name).context("failed to greet")?;
            if *json {
                serde_json::to_writer(&mut *out, &greeting)?;
                writeln!(out)?;
            } else {
                writeln!(out, "{}", greeting.message)?;
            }
        }
    }
    Ok(())
}

/// ログは標準エラーに出し、標準出力 (コマンドの結果) と混ざらないようにする。
fn init_logging(verbose: u8) {
    let default_level = match verbose {
        0 => "warn",
        1 => "info",
        _ => "debug",
    };
    let filter =
        EnvFilter::try_from_env("MYAPP_LOG").unwrap_or_else(|_| EnvFilter::new(default_level));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_with(args: &[&str]) -> Result<String> {
        let cli = Cli::try_parse_from(args)?;
        let mut out = Vec::new();
        run(&cli, &mut out)?;
        Ok(String::from_utf8(out)?)
    }

    #[test]
    fn hello_prints_message() {
        assert_eq!(
            run_with(&["myapp", "hello", "Ferris"]).unwrap(),
            "Hello, Ferris!\n"
        );
    }

    #[test]
    fn hello_prints_json() {
        assert_eq!(
            run_with(&["myapp", "hello", "Ferris", "--json"]).unwrap(),
            "{\"name\":\"Ferris\",\"message\":\"Hello, Ferris!\"}\n"
        );
    }

    #[test]
    fn hello_fails_on_empty_name() {
        let err = run_with(&["myapp", "hello", " "]).unwrap_err();
        assert!(format!("{err:#}").contains("name must not be empty"));
    }

    #[test]
    fn cli_definition_is_valid() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
