use crate::progress::ProgressTracker;
use crate::utils::{build_path, colorize_status, format_duration, parse_cookies, parse_headers};
use anyhow::{anyhow, Result};
use colored::*;
use reqwest::{
    header::{HeaderMap, HeaderValue, AUTHORIZATION, HeaderName},
    Client,
};
use serde::{Deserialize, Serialize};
use base64::Engine;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tokio::time::sleep;
use url::Url;

#[derive(Debug, Clone)]
pub struct ScannerConfig {
    pub url: String,
    pub wordlist_path: PathBuf,
    pub threads: usize,
    pub timeout: u64,
    pub include_status: Vec<u16>,
    pub exclude_status: Vec<u16>,
    pub size_filter: Vec<usize>,
    pub extensions: Vec<String>,
    pub headers: Vec<String>,
    pub auth: Option<String>,
    pub cookies: Vec<String>,
    pub delay: Option<u64>,
    pub recursive: bool,
    pub proxy: Option<String>,
    pub quiet: bool,
    pub verbose: bool,
    pub json_output: bool,
    pub output_file: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub url: String,
    pub status: u16,
    pub size: usize,
    pub location: Option<String>,
    pub duration: f64,
}

#[derive(Debug, Clone)]
pub struct Fake404Response {
    pub status: u16,
    pub size: usize,
    pub content: String,
}

pub struct Scanner {
    config: ScannerConfig,
    client: Client,
    progress: ProgressTracker,
    fake_404: Option<Fake404Response>,
    results: Vec<ScanResult>,
}

impl Scanner {
    pub async fn new(config: ScannerConfig) -> Result<Self> {
        // Validate URL
        let _url = Url::parse(&config.url)
            .map_err(|e| anyhow!("Invalid URL: {}", e))?;

        // Build HTTP client
        let mut client_builder = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout))
            .user_agent("dirseeker/0.1.0");

        // Add proxy if specified
        if let Some(proxy) = &config.proxy {
            client_builder = client_builder.proxy(reqwest::Proxy::http(proxy)?);
        }

        let client = client_builder.build()?;

        // Count total words for progress tracking
        let total_words = Self::count_words(&config.wordlist_path, &config.extensions)?;
        let progress = ProgressTracker::new(total_words, config.quiet);

        Ok(Self {
            config,
            client,
            progress,
            fake_404: None,
            results: Vec::new(),
        })
    }

    fn count_words(wordlist_path: &PathBuf, extensions: &[String]) -> Result<usize> {
        let file = File::open(wordlist_path)?;
        let reader = BufReader::new(file);
        let mut count = 0;

        for line in reader.lines() {
            let word = line?.trim().to_string();
            if !word.is_empty() {
                count += 1;
                // Add extension variations
                for _ext in extensions {
                    count += 1;
                }
            }
        }

        Ok(count)
    }

    pub async fn run(&mut self) -> Result<()> {
        println!("🎯 Target: {}", self.config.url);
        println!("📁 Wordlist: {}", self.config.wordlist_path.display());
        println!("🧵 Threads: {}", self.config.threads);
        println!("⏱️  Timeout: {}s", self.config.timeout);
        println!();

        // Perform fuzzy 404 detection
        if !self.config.quiet {
            print!("🔍 Detecting fake 404 responses... ");
        }
        self.detect_fake_404().await?;
        if !self.config.quiet {
            println!("{}", "Done".green());
        }

        // Read wordlist and create tasks
        let words = self.read_wordlist().await?;
        let total_words = words.len();

        if !self.config.quiet {
            println!("📋 Loaded {} words from wordlist", total_words);
            println!();
        }

        // Create semaphore for concurrency control
        let semaphore = Arc::new(tokio::sync::Semaphore::new(self.config.threads));
        let mut tasks = Vec::new();

        for word in words {
            let semaphore = semaphore.clone();
            let client = self.client.clone();
            let config = self.config.clone();
            let progress = self.progress.clone();
            let fake_404 = self.fake_404.clone();

            let task = tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();
                let result = Self::scan_path(&client, &config, &word, &fake_404).await;
                progress.increment().await;
                result
            });

            tasks.push(task);

            // Add delay if specified
            if let Some(delay) = self.config.delay {
                sleep(Duration::from_millis(delay)).await;
            }
        }

        // Wait for all tasks to complete
        for task in tasks {
            if let Ok(Ok(Some(result))) = task.await {
                self.results.push(result);
            }
        }

        self.progress.finish().await;
        self.print_results().await?;
        self.save_results().await?;

        Ok(())
    }

    async fn detect_fake_404(&mut self) -> Result<()> {
        let fake_path = format!("dirseeker-random-test-{}", rand::random::<u32>());
        let fake_url = build_path(&self.config.url, &fake_path);

        let headers = self.build_headers().await?;
        let response = self.client.get(&fake_url).headers(headers).send().await;

        if let Ok(resp) = response {
            let status = resp.status().as_u16();
            let content = resp.text().await.unwrap_or_default();
            let size = content.len();

            self.fake_404 = Some(Fake404Response {
                status,
                size,
                content,
            });
        }

        Ok(())
    }

    async fn read_wordlist(&self) -> Result<Vec<String>> {
        let file = File::open(&self.config.wordlist_path)?;
        let reader = BufReader::new(file);
        let mut words = Vec::new();

        for line in reader.lines() {
            let word = line?.trim().to_string();
            if !word.is_empty() {
                words.push(word.clone());
                
                // Add extension variations
                for ext in &self.config.extensions {
                    words.push(format!("{}.{}", word, ext));
                }
            }
        }

        Ok(words)
    }

    async fn build_headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();

        // Parse custom headers
        if !self.config.headers.is_empty() {
            let header_map = parse_headers(&self.config.headers).map_err(|e| anyhow!("{}", e))?;
            for (key, value) in header_map {
                if let Ok(header_name) = key.parse::<HeaderName>() {
                    headers.insert(header_name, HeaderValue::from_str(&value)?);
                }
            }
        }

        // Add cookies
        if !self.config.cookies.is_empty() {
            let cookie_map = parse_cookies(&self.config.cookies).map_err(|e| anyhow!("{}", e))?;
            let cookie_string = cookie_map
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>()
                .join("; ");
            headers.insert("Cookie", HeaderValue::from_str(&cookie_string)?);
        }

        Ok(headers)
    }

    async fn scan_path(
        client: &Client,
        config: &ScannerConfig,
        word: &str,
        fake_404: &Option<Fake404Response>,
    ) -> Result<Option<ScanResult>> {
        let start_time = Instant::now();
        let url = build_path(&config.url, word);

        let mut request = client.get(&url);

        // Add headers
        if !config.headers.is_empty() {
            let header_map = parse_headers(&config.headers).map_err(|e| anyhow!("{}", e))?;
            for (key, value) in header_map {
                request = request.header(key, value);
            }
        }

        // Add authentication
        if let Some(auth) = &config.auth {
            if let Some((user, pass)) = auth.split_once(':') {
                let auth_header = format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", user, pass).as_bytes()));
                request = request.header(AUTHORIZATION, auth_header);
            }
        }

        // Add cookies
        if !config.cookies.is_empty() {
            let cookie_map = parse_cookies(&config.cookies).map_err(|e| anyhow!("{}", e))?;
            let cookie_string = cookie_map
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>()
                .join("; ");
            request = request.header("Cookie", cookie_string);
        }

        let response = request.send().await;

        match response {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let location = resp.headers().get("Location").and_then(|h| h.to_str().ok()).map(|s| s.to_string());
                let content = resp.text().await.unwrap_or_default();
                let size = content.len();
                let duration = start_time.elapsed().as_secs_f64();

                // Check if this matches our fake 404
                if let Some(fake) = fake_404 {
                    if status == fake.status && size == fake.size && content == fake.content {
                        return Ok(None); // Skip soft 404s
                    }
                }

                // Apply filters
                if !config.include_status.is_empty() && !config.include_status.contains(&status) {
                    return Ok(None);
                }

                if config.exclude_status.contains(&status) {
                    return Ok(None);
                }

                if !config.size_filter.is_empty() && !config.size_filter.contains(&size) {
                    return Ok(None);
                }

                let result = ScanResult {
                    url,
                    status,
                    size,
                    location,
                    duration,
                };

                // Print result immediately
                Self::print_result(&result, config.verbose);

                Ok(Some(result))
            }
            Err(e) => {
                if config.verbose {
                    eprintln!("❌ Error scanning {}: {}", url, e);
                }
                Ok(None)
            }
        }
    }

    fn print_result(result: &ScanResult, verbose: bool) {
        let status_color = colorize_status(result.status);
        let size_str = if result.size > 1024 {
            format!("{:.1}KB", result.size as f64 / 1024.0)
        } else {
            result.size.to_string()
        };

        let mut output = format!(
            "[{}] {} - {} - {}",
            status_color,
            result.url,
            size_str,
            format_duration(Duration::from_secs_f64(result.duration))
        );

        if let Some(location) = &result.location {
            output.push_str(&format!(" -> {}", location));
        }

        println!("{}", output);

        if verbose {
            println!("   Duration: {}", format_duration(Duration::from_secs_f64(result.duration)));
        }
    }

    async fn print_results(&self) -> Result<()> {
        if self.results.is_empty() {
            println!("{}", "No results found.".yellow());
            return Ok(());
        }

        println!();
        println!("📊 Scan Results:");
        println!("Found {} paths", self.results.len());

        // Group by status code
        let mut status_groups: HashMap<u16, Vec<&ScanResult>> = HashMap::new();
        for result in &self.results {
            status_groups.entry(result.status).or_default().push(result);
        }

        for (status, results) in status_groups {
            let status_color = colorize_status(status);
            println!("  {}: {} paths", status_color, results.len());
        }
        Ok(())
    }

    async fn save_results(&self) -> Result<()> {
        if let Some(output_path) = &self.config.output_file {
            let mut file = File::create(output_path)?;
            
            if self.config.json_output {
                let json = serde_json::to_string_pretty(&self.results)?;
                file.write_all(json.as_bytes())?;
            } else {
                for result in &self.results {
                    let line = format!(
                        "{}\t{}\t{}\t{}\n",
                        result.url,
                        result.status,
                        result.size,
                        result.location.as_deref().unwrap_or("")
                    );
                    file.write_all(line.as_bytes())?;
                }
            }
            
            println!("💾 Results saved to: {}", output_path.display());
        }
        Ok(())
    }
}

use std::sync::Arc;
