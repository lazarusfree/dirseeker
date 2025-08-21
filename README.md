# DirSeeker 🔍

A high-performance directory brute-forcing tool written in Rust, inspired by tools like `feroxbuster` and `gobuster`.

**Made with love by n0vember**

## Features ✨

- 🚀 **High Performance**: Async/await with configurable concurrency
- 🎨 **Beautiful UI**: Colored output, progress bars, and spinning indicators
- 🔍 **Smart Detection**: Fuzzy 404 detection to avoid false positives
- 🛡️ **Flexible Filtering**: Filter by status codes, response sizes, and more
- 🔐 **Authentication**: HTTP Basic Auth and cookie support
- 🌐 **Proxy Support**: HTTP proxy integration (e.g., Burp Suite)
- 📁 **Extensions**: Try multiple file extensions automatically
- 📊 **Output Formats**: Save results in plain text or JSON
- ⚡ **Rate Limiting**: Configurable delays between requests

## Installation 🛠️

### Prerequisites
- Rust 1.70+ and Cargo

### Build from Source
```bash
git clone <repository>
cd dirseeker
cargo build --release
```

The binary will be available at `target/release/dirseeker`.

## Usage 📖

### Basic Usage
```bash
# Basic scan
./dirseeker --url http://example.com --wordlist wordlist.txt

# With custom threads and timeout
./dirseeker --url http://example.com --wordlist wordlist.txt --threads 100 --timeout 15
```

### Advanced Features

#### Status Code Filtering
```bash
# Include specific status codes
./dirseeker --url http://example.com --wordlist wordlist.txt --status 200,301,403

# Exclude specific status codes
./dirseeker --url http://example.com --wordlist wordlist.txt --exclude 404,500
```

#### Authentication & Headers
```bash
# HTTP Basic Auth
./dirseeker --url http://example.com --wordlist wordlist.txt --auth "admin:password"

# Custom headers
./dirseeker --url http://example.com --wordlist wordlist.txt \
  --header "User-Agent: CustomBot/1.0" \
  --header "X-API-Key: your-api-key"

# Cookies
./dirseeker --url http://example.com --wordlist wordlist.txt \
  --cookie "session=abc123" \
  --cookie "token=xyz789"
```

#### File Extensions
```bash
# Try multiple extensions
./dirseeker --url http://example.com --wordlist wordlist.txt --ext php,html,bak,txt
```

#### Proxy Support
```bash
# Use HTTP proxy
./dirseeker --url http://example.com --wordlist wordlist.txt --proxy http://127.0.0.1:8080
```

#### Output Options
```bash
# Save results to file
./dirseeker --url http://example.com --wordlist wordlist.txt --output results.txt

# JSON output
./dirseeker --url http://example.com --wordlist wordlist.txt --output results.json --json-output

# Quiet mode (no progress bar)
./dirseeker --url http://example.com --wordlist wordlist.txt --quiet

# Verbose mode
./dirseeker --url http://example.com --wordlist wordlist.txt --verbose
```

#### Rate Limiting
```bash
# Add delay between requests (milliseconds)
./dirseeker --url http://example.com --wordlist wordlist.txt --delay 100
```

## Command Line Options 📋

| Option | Description | Default |
|--------|-------------|---------|
| `-u, --url` | Target URL to scan | Required |
| `-w, --wordlist` | Wordlist file path | Required |
| `-t, --threads` | Number of concurrent threads | 50 |
| `--status` | Status codes to include | 200,301,302,403 |
| `--exclude` | Status codes to exclude | None |
| `--timeout` | Request timeout in seconds | 10 |
| `--header` | Custom headers (can be used multiple times) | None |
| `-o, --output` | Output file to save results | None |
| `--size` | Response size filter | None |
| `--auth` | HTTP Basic Auth (user:pass) | None |
| `--cookie` | Cookies (can be used multiple times) | None |
| `--delay` | Delay between requests in milliseconds | None |
| `--recursive` | Enable recursive scanning | false |
| `--ext` | File extensions to try | None |
| `--proxy` | HTTP proxy (e.g., http://host:port) | None |
| `-q, --quiet` | Quiet mode (suppress progress bar) | false |
| `-v, --verbose` | Verbose output | false |
| `--json-output` | Output results in JSON format | false |

## Output Format 📊

### Console Output
```
[200] http://example.com/admin - 1.2KB - 0.045s
[301] http://example.com/login - 0B - 0.032s -> /login/
[403] http://example.com/config - 0B - 0.028s
```

### File Output (Plain Text)
```
http://example.com/admin	200	1234	
http://example.com/login	301	0	/login/
http://example.com/config	403	0	
```

### JSON Output
```json
[
  {
    "url": "http://example.com/admin",
    "status": 200,
    "size": 1234,
    "location": null,
    "duration": 0.045
  }
]
```

## Examples 🎯

### WordPress Site Scan
```bash
./dirseeker --url http://wordpress-site.com \
  --wordlist wordlist.txt \
  --ext php,html \
  --status 200,301,403 \
  --output wp-results.txt
```

### API Endpoint Discovery
```bash
./dirseeker --url http://api.example.com \
  --wordlist api-endpoints.txt \
  --status 200,201,401,403 \
  --header "Authorization: Bearer token123" \
  --json-output \
  --output api-results.json
```

### Rate-Limited Scan
```bash
./dirseeker --url http://example.com \
  --wordlist wordlist.txt \
  --threads 10 \
  --delay 500 \
  --timeout 30
```

## Security Notice ⚠️

**⚠️ Warning: Only use on systems you have authorized access to.**

This tool is designed for security testing and penetration testing purposes. Always ensure you have proper authorization before scanning any target.

## Contributing 🤝

Contributions are welcome! Please feel free to submit a Pull Request.

## License 📄

This project is licensed under the GPL-v3.0 License - see the LICENSE file for details.

---

**Made with love by n0vember** ❤️
