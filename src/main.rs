use clap::Parser;
use std::path::PathBuf;

mod scanner;
mod utils;
mod progress;

use scanner::Scanner;
use utils::{print_logo, print_warning};

#[derive(Parser, Debug)]
#[command(
    name = "dirseeker",
    about = "A high-performance directory brute-forcing tool",
    version,
    author = "Made with love by n0vember"
)]
struct Args {
    /// Target URL to scan
    #[arg(short, long, required = true)]
    url: String,

    /// Wordlist file path
    #[arg(short, long, required = true)]
    wordlist: PathBuf,

    /// Number of concurrent threads
    #[arg(short, long, default_value = "50")]
    threads: usize,

    /// Status codes to include (comma-separated)
    #[arg(long, default_value = "200,301,302,403")]
    status: String,

    /// Status codes to exclude (comma-separated)
    #[arg(long)]
    exclude: Option<String>,

    /// Request timeout in seconds
    #[arg(long, default_value = "10")]
    timeout: u64,

    /// Custom headers (can be used multiple times)
    #[arg(long)]
    header: Vec<String>,

    /// Output file to save results
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Response size filter (comma-separated)
    #[arg(long)]
    size: Option<String>,

    /// HTTP Basic Auth (user:pass)
    #[arg(long)]
    auth: Option<String>,

    /// Cookies (can be used multiple times)
    #[arg(long)]
    cookie: Vec<String>,

    /// Delay between requests in milliseconds
    #[arg(long)]
    delay: Option<u64>,

    /// Enable recursive scanning
    #[arg(long)]
    recursive: bool,

    /// File extensions to try (comma-separated)
    #[arg(long)]
    ext: Option<String>,

    /// HTTP proxy (e.g., http://host:port)
    #[arg(long)]
    proxy: Option<String>,

    /// Quiet mode (suppress progress bar)
    #[arg(short, long)]
    quiet: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Output results in JSON format
    #[arg(long)]
    json_output: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Print logo and warning
    print_logo();
    print_warning();

    // Parse status codes
    let include_status: Vec<u16> = args
        .status
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    let exclude_status: Vec<u16> = args
        .exclude
        .as_deref()
        .unwrap_or("")
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    // Parse size filter
    let size_filter: Vec<usize> = args
        .size
        .as_deref()
        .unwrap_or("")
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    // Parse extensions
    let extensions: Vec<String> = args
        .ext
        .as_deref()
        .unwrap_or("")
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    // Create scanner configuration
    let config = scanner::ScannerConfig {
        url: args.url,
        wordlist_path: args.wordlist,
        threads: args.threads,
        timeout: args.timeout,
        include_status,
        exclude_status,
        size_filter,
        extensions,
        headers: args.header,
        auth: args.auth,
        cookies: args.cookie,
        delay: args.delay,
        recursive: args.recursive,
        proxy: args.proxy,
        quiet: args.quiet,
        verbose: args.verbose,
        json_output: args.json_output,
        output_file: args.output,
    };

    // Create and run scanner
    let mut scanner = Scanner::new(config).await?;
    scanner.run().await?;

    Ok(())
}
