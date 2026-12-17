use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone, Utc};

use crate::files::types::{FileEntry, join_remote_path};

/// Extrait le chemin d'une réponse FTP `257 "..." ...`.
#[must_use]
pub fn parse_pwd_response(line: &str) -> Option<String> {
    let start = line.find('"')?;
    let rest = &line[start + 1..];
    let end = rest.find('"')?;
    let raw = rest[..end].replace("\"\"", "\"");
    Some(raw)
}

/// Extrait `(ip, port)` d'une réponse FTP `227 Entering Passive Mode (h1,h2,h3,h4,p1,p2)`.
#[must_use]
pub fn parse_pasv_response(line: &str) -> Option<(String, u16)> {
    let open = line.find('(')?;
    let close = line[open + 1..].find(')')?;
    let inside = &line[open + 1..open + 1 + close];
    let nums: Vec<u16> = inside
        .split(',')
        .filter_map(|s| s.trim().parse::<u16>().ok())
        .collect();
    if nums.len() != 6 {
        return None;
    }
    let ip = format!("{}.{}.{}.{}", nums[0], nums[1], nums[2], nums[3]);
    let port = nums[4] * 256 + nums[5];
    Some((ip, port))
}

/// Extrait le port d'une réponse FTP `229 Entering Extended Passive Mode (|||port|)`.
#[must_use]
pub fn parse_epsv_response(line: &str) -> Option<u16> {
    let open = line.find('(')?;
    let close = line[open + 1..].find(')')?;
    let inside = &line[open + 1..open + 1 + close];
    let delim = inside.chars().next()?;
    let trimmed = inside.trim_matches(delim);
    trimmed.parse::<u16>().ok()
}

/// Parse un listing `MLSD` (RFC 3659) en liste d'entrées.
#[must_use]
pub fn parse_mlsd_listing(raw: &str, base_dir: &str) -> Vec<FileEntry> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            continue;
        }
        let Some((facts_str, raw_name)) = trimmed.split_once(' ') else {
            continue;
        };
        let name = raw_name.trim_start_matches(' ');
        if name.is_empty() || name == "." || name == ".." {
            continue;
        }

        let mut is_dir = false;
        let mut is_symlink = false;
        let mut size = 0u64;
        let mut modified_at = None;
        let mut perm_str = None;

        for fact in facts_str.split(';').filter(|f| !f.is_empty()) {
            let Some((k, v)) = fact.split_once('=') else {
                continue;
            };
            match k.to_ascii_lowercase().as_str() {
                "type" => {
                    let vl = v.to_ascii_lowercase();
                    if vl == "dir" {
                        is_dir = true;
                    } else if vl == "cdir" || vl == "pdir" {
                        is_dir = true;
                        if name == "." || name == ".." {
                            continue;
                        }
                    } else if vl.starts_with("os.unix=slink") || vl == "symlink" {
                        is_symlink = true;
                    }
                }
                "size" => {
                    size = v.parse::<u64>().unwrap_or(0);
                }
                "modify" => {
                    modified_at = parse_mlsd_time(v);
                }
                "unix.mode" | "perm" => {
                    perm_str = Some(v.to_string());
                }
                _ => {}
            }
        }

        out.push(FileEntry {
            name: name.to_string(),
            path: join_remote_path(base_dir, name),
            is_dir,
            is_symlink,
            size: if is_dir { 0 } else { size },
            modified_at,
            permissions: perm_str,
        });
    }
    sort_entries(&mut out);
    out
}

/// Parse un listing `LIST` (format Unix `ls -l` ou Windows/IIS DOS).
#[must_use]
pub fn parse_list_listing(raw: &str, base_dir: &str) -> Vec<FileEntry> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() || trimmed.starts_with("total ") {
            continue;
        }
        let parsed = if matches!(
            trimmed.as_bytes().first(),
            Some(b'd' | b'-' | b'l' | b'c' | b'b' | b'p' | b's')
        ) {
            parse_unix_list_line(trimmed, base_dir)
        } else {
            parse_windows_list_line(trimmed, base_dir)
        };
        if let Some(entry) = parsed
            && entry.name != "."
            && entry.name != ".."
        {
            out.push(entry);
        }
    }
    sort_entries(&mut out);
    out
}

fn parse_unix_list_line(line: &str, base_dir: &str) -> Option<FileEntry> {
    let mut parts = Vec::with_capacity(8);
    let mut rest = line.trim_start();
    for _ in 0..8 {
        let ws = rest.find(char::is_whitespace)?;
        parts.push(&rest[..ws]);
        rest = rest[ws..].trim_start();
    }
    if rest.is_empty() {
        return None;
    }

    let perms = parts[0];
    let is_dir = perms.starts_with('d');
    let is_symlink = perms.starts_with('l');
    let size = parts[4].parse::<u64>().unwrap_or(0);
    let date_slice = format!("{} {} {}", parts[5], parts[6], parts[7]);
    let modified_at = parse_unix_list_date(&date_slice);

    let raw_name = if is_symlink {
        rest.split(" -> ").next().unwrap_or(rest).trim()
    } else {
        rest
    };

    Some(FileEntry {
        name: raw_name.to_string(),
        path: join_remote_path(base_dir, raw_name),
        is_dir,
        is_symlink,
        size: if is_dir { 0 } else { size },
        modified_at,
        permissions: Some(perms.to_string()),
    })
}

fn parse_windows_list_line(line: &str, base_dir: &str) -> Option<FileEntry> {
    let mut rest = line.trim_start();
    let date_end = rest.find(char::is_whitespace)?;
    let date_part = &rest[..date_end];
    rest = rest[date_end..].trim_start();

    let time_end = rest.find(char::is_whitespace)?;
    let time_part = &rest[..time_end];
    rest = rest[time_end..].trim_start();

    let size_or_dir_end = rest.find(char::is_whitespace)?;
    let size_or_dir = &rest[..size_or_dir_end];
    let name = rest[size_or_dir_end..].trim_start();
    if name.is_empty() {
        return None;
    }

    let is_dir = size_or_dir.eq_ignore_ascii_case("<DIR>");
    let size = if is_dir {
        0
    } else {
        size_or_dir.parse::<u64>().unwrap_or(0)
    };
    let modified_at = parse_windows_datetime(date_part, time_part);

    Some(FileEntry {
        name: name.to_string(),
        path: join_remote_path(base_dir, name),
        is_dir,
        is_symlink: false,
        size,
        modified_at,
        permissions: None,
    })
}

fn parse_mlsd_time(val: &str) -> Option<DateTime<Utc>> {
    let clean = val.split('.').next().unwrap_or(val);
    if clean.len() < 14 {
        return None;
    }
    let dt = NaiveDateTime::parse_from_str(&clean[..14], "%Y%m%d%H%M%S").ok()?;
    Some(Utc.from_utc_datetime(&dt))
}

fn parse_unix_list_date(slice: &str) -> Option<DateTime<Utc>> {
    let tokens: Vec<&str> = slice.split_whitespace().collect();
    if tokens.len() != 3 {
        return None;
    }
    let month = match tokens[0].to_ascii_lowercase().as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => return None,
    };
    let day: u32 = tokens[1].parse().ok()?;
    if tokens[2].contains(':') {
        let mut hm = tokens[2].split(':');
        let hour: u32 = hm.next()?.parse().ok()?;
        let min: u32 = hm.next()?.parse().ok()?;
        let year = Utc::now().year();
        let d = NaiveDate::from_ymd_opt(year, month, day)?;
        let dt = d.and_hms_opt(hour, min, 0)?;
        Some(Utc.from_utc_datetime(&dt))
    } else {
        let year: i32 = tokens[2].parse().ok()?;
        let d = NaiveDate::from_ymd_opt(year, month, day)?;
        let dt = d.and_hms_opt(0, 0, 0)?;
        Some(Utc.from_utc_datetime(&dt))
    }
}

fn parse_windows_datetime(date_str: &str, time_str: &str) -> Option<DateTime<Utc>> {
    let date = NaiveDate::parse_from_str(date_str, "%m-%d-%y")
        .or_else(|_| NaiveDate::parse_from_str(date_str, "%Y-%m-%d"))
        .ok()?;
    let time_fmt = if time_str.ends_with('M') || time_str.ends_with('m') {
        "%I:%M%p"
    } else {
        "%H:%M"
    };
    let time = chrono::NaiveTime::parse_from_str(time_str, time_fmt).ok()?;
    Some(Utc.from_utc_datetime(&date.and_time(time)))
}

pub fn sort_entries(entries: &mut [FileEntry]) {
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}
