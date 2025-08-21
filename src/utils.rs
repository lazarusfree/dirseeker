use colored::*;
use std::collections::HashMap;
use std::time::Duration;

pub fn print_logo() {
    println!(
        r#"
{}  ██████╗ ██╗██████╗ ███████╗███████╗███████╗██╗  ██╗███████╗██████╗ 
{}  ██╔══██╗██║██╔══██╗██╔════╝██╔════╝██╔════╝██║ ██╔╝██╔════╝██╔══██╗
{}  ██║  ██║██║██████╔╝███████╗█████╗  █████╗  █████╔╝ █████╗  ██████╔╝
{}  ██║  ██║██║██╔══██╗╚════██║██╔══╝  ██╔══╝  ██╔═██╗ ██╔══╝  ██╔══██╗
{}  ██████╔╝██║██║  ██║███████║███████╗███████╗██║  ██╗███████╗██║  ██║
{}  ╚═════╝ ╚═╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝
"#,
        "█".red(),
        "█".red(),
        "█".red(),
        "█".red(),
        "█".red(),
        "█".red()
    );
    println!("{}", "Made with love by n0vember".purple().bold());
    println!();
}

pub fn print_warning() {
    println!("{}", "⚠️  Warning: Only use on systems you have authorized access to.".yellow().bold());
    println!();
}

pub fn colorize_status(status: u16) -> String {
    match status {
        200..=299 => status.to_string().green().to_string(),
        300..=399 => status.to_string().yellow().to_string(),
        400..=499 => status.to_string().red().to_string(),
        500..=599 => status.to_string().blue().to_string(),
        _ => status.to_string().white().to_string(),
    }
}

pub fn format_duration(duration: Duration) -> String {
    let secs = duration.as_secs();
    let millis = duration.subsec_millis();
    
    if secs > 0 {
        format!("{}.{:03}s", secs, millis)
    } else {
        format!("{}ms", millis)
    }
}

pub fn parse_headers(headers: &[String]) -> Result<HashMap<String, String>, String> {
    let mut header_map = HashMap::new();
    
    for header in headers {
        if let Some(pos) = header.find(':') {
            let key = header[..pos].trim().to_string();
            let value = header[pos + 1..].trim().to_string();
            header_map.insert(key, value);
        } else {
            return Err(format!("Invalid header format: {}", header));
        }
    }
    
    Ok(header_map)
}

pub fn parse_cookies(cookies: &[String]) -> Result<HashMap<String, String>, String> {
    let mut cookie_map = HashMap::new();
    
    for cookie in cookies {
        if let Some(pos) = cookie.find('=') {
            let key = cookie[..pos].trim().to_string();
            let value = cookie[pos + 1..].trim().to_string();
            cookie_map.insert(key, value);
        } else {
            return Err(format!("Invalid cookie format: {}", cookie));
        }
    }
    
    Ok(cookie_map)
}

pub fn normalize_url(url: &str) -> String {
    let mut url = url.to_string();
    if !url.ends_with('/') {
        url.push('/');
    }
    url
}

pub fn build_path(base_url: &str, path: &str) -> String {
    let base = if base_url.ends_with('/') {
        &base_url[..base_url.len() - 1]
    } else {
        base_url
    };
    
    let path = if path.starts_with('/') {
        &path[1..]
    } else {
        path
    };
    
    format!("{}/{}", base, path)
}
