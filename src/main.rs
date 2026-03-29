use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;

const UNCLASSIFIED_REPORT_NAME: &str = "unclassified-files.txt";

const CATEGORY_DIRS: &[(Category, &str)] = &[
    (Category::Compressed, "Compressed"),
    (Category::Audio, "Audio"),
    (Category::Documents, "Documents"),
    (Category::Images, "Images"),
    (Category::Isos, "ISOs"),
    (Category::Programs, "Programs"),
    (Category::Subtitles, "Subtitles"),
    (Category::Torrents, "Torrents"),
    (Category::Videos, "Videos"),
    (Category::Others, "Others"),
];

const PROGRAM_PLATFORM_DIRS: &[(ProgramPlatform, &str)] = &[
    (ProgramPlatform::Linux, "Linux"),
    (ProgramPlatform::Windows, "Windows"),
    (ProgramPlatform::Android, "Android"),
    (ProgramPlatform::Ios, "iOS"),
    (ProgramPlatform::HarmonyOs, "HarmonyOS"),
    (ProgramPlatform::MacOs, "macOS"),
    (ProgramPlatform::Other, "Other"),
];

const COMPRESSED_EXTENSIONS: &[&str] = &[
    ".7z",
    ".bz2",
    ".gz",
    ".rar",
    ".tar",
    ".tar.bz2",
    ".tar.gz",
    ".tar.xz",
    ".tbz",
    ".tbz2",
    ".tgz",
    ".txz",
    ".xz",
    ".zip",
    ".zst",
];

const AUDIO_EXTENSIONS: &[&str] = &[
    ".aac",
    ".ac3",
    ".aiff",
    ".alac",
    ".ape",
    ".flac",
    ".m4a",
    ".mp3",
    ".ogg",
    ".opus",
    ".wav",
    ".wma",
];

const DOCUMENT_EXTENSIONS: &[&str] = &[
    ".azw3",
    ".chm",
    ".csv",
    ".doc",
    ".docx",
    ".epub",
    ".html",
    ".htm",
    ".json",
    ".log",
    ".md",
    ".mobi",
    ".ods",
    ".odt",
    ".odp",
    ".pdf",
    ".ppt",
    ".pptx",
    ".rtf",
    ".txt",
    ".xls",
    ".xlsx",
    ".xml",
    ".yml",
    ".yaml",
];

const IMAGE_EXTENSIONS: &[&str] = &[
    ".avif",
    ".bmp",
    ".cr2",
    ".gif",
    ".heic",
    ".heif",
    ".jpeg",
    ".jpg",
    ".nef",
    ".png",
    ".raw",
    ".svg",
    ".tif",
    ".tiff",
    ".webp",
];

const ISO_EXTENSIONS: &[&str] = &[".iso"];

const SUBTITLE_EXTENSIONS: &[&str] = &[".ass", ".idx", ".lrc", ".srt", ".ssa", ".sub", ".vtt"];

const TORRENT_EXTENSIONS: &[&str] = &[".metalink", ".torrent"];

const VIDEO_EXTENSIONS: &[&str] = &[
    ".avi",
    ".flv",
    ".m4v",
    ".mkv",
    ".mov",
    ".mp4",
    ".mpeg",
    ".mpg",
    ".ts",
    ".webm",
    ".wmv",
];

const PROGRAM_EXTENSION_PLATFORMS: &[(&str, ProgramPlatform)] = &[
    (".apk", ProgramPlatform::Android),
    (".apks", ProgramPlatform::Android),
    (".appimage", ProgramPlatform::Linux),
    (".appx", ProgramPlatform::Windows),
    (".bin", ProgramPlatform::Other),
    (".deb", ProgramPlatform::Linux),
    (".dmg", ProgramPlatform::MacOs),
    (".exe", ProgramPlatform::Windows),
    (".flatpakref", ProgramPlatform::Linux),
    (".flatpakrepo", ProgramPlatform::Linux),
    (".hap", ProgramPlatform::HarmonyOs),
    (".ipa", ProgramPlatform::Ios),
    (".msi", ProgramPlatform::Windows),
    (".msix", ProgramPlatform::Windows),
    (".pkg", ProgramPlatform::MacOs),
    (".rpm", ProgramPlatform::Linux),
    (".run", ProgramPlatform::Linux),
];

const PROGRAM_MIME_PLATFORMS: &[(&str, ProgramPlatform)] = &[
    ("application/vnd.android.package-archive", ProgramPlatform::Android),
    ("application/x-debian-package", ProgramPlatform::Linux),
    ("application/x-executable", ProgramPlatform::Linux),
    ("application/x-ms-dos-executable", ProgramPlatform::Windows),
    ("application/x-msi", ProgramPlatform::Windows),
    ("application/x-pie-executable", ProgramPlatform::Linux),
    ("application/x-rpm", ProgramPlatform::Linux),
];

const PROGRAM_NAME_HINTS: &[(ProgramPlatform, &[&str])] = &[
    (ProgramPlatform::Android, &["android"]),
    (ProgramPlatform::Windows, &["windows", "win64", "win32"]),
    (ProgramPlatform::Linux, &["linux"]),
    (ProgramPlatform::Ios, &["ios", "iphone", "ipad"]),
    (
        ProgramPlatform::HarmonyOs,
        &["harmony", "harmonyos", "ohos", "hongmeng"],
    ),
    (ProgramPlatform::MacOs, &["macos", "osx", "darwin"]),
];

const COMPRESSED_MIME_TYPES: &[&str] = &[
    "application/gzip",
    "application/x-7z-compressed",
    "application/x-bzip2",
    "application/x-gzip",
    "application/x-rar",
    "application/x-rar-compressed",
    "application/x-tar",
    "application/x-xz",
    "application/zip",
];

const DOCUMENT_MIME_TYPES: &[&str] = &[
    "application/epub+zip",
    "application/json",
    "application/msword",
    "application/pdf",
    "application/rtf",
    "application/vnd.ms-excel",
    "application/vnd.ms-powerpoint",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/xml",
    "text/plain",
    "text/html",
    "text/markdown",
    "text/xml",
];

const ISO_MIME_TYPES: &[&str] = &["application/x-iso9660-image"];
const TORRENT_MIME_TYPES: &[&str] = &["application/x-bittorrent"];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Category {
    Compressed,
    Audio,
    Documents,
    Images,
    Isos,
    Programs,
    Subtitles,
    Torrents,
    Videos,
    Others,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum ProgramPlatform {
    Linux,
    Windows,
    Android,
    Ios,
    HarmonyOs,
    MacOs,
    Other,
}

#[derive(Clone, Debug)]
struct ClassificationResult {
    category: Category,
    matched_by: String,
    detected_mime: Option<String>,
    program_platform: Option<ProgramPlatform>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let config = load_config(&config_path())?;

    if args.get(1).is_some_and(|arg| arg == "--scan-downloads") {
        run_batch_mode(&config)
    } else {
        run_hook_mode(&args, &config)
    }
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

fn config_path() -> PathBuf {
    home_dir().join(".config/aria2/aria2.conf")
}

fn load_config(path: &Path) -> io::Result<HashMap<String, String>> {
    let mut config = HashMap::new();
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(config),
        Err(err) => return Err(err),
    };

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            config.insert(key.trim().to_string(), value.trim().to_string());
        }
    }

    Ok(config)
}

fn get_download_dir(config: &HashMap<String, String>) -> PathBuf {
    config
        .get("dir")
        .map(expand_tilde)
        .unwrap_or_else(|| home_dir().join("Downloads"))
}

fn expand_tilde(value: &String) -> PathBuf {
    if value == "~" {
        return home_dir();
    }
    if let Some(stripped) = value.strip_prefix("~/") {
        return home_dir().join(stripped);
    }
    PathBuf::from(value)
}

fn run_hook_mode(args: &[String], config: &HashMap<String, String>) -> io::Result<()> {
    let download_dir = get_download_dir(config);
    let category_paths = ensure_directories(&download_dir)?;
    let paths = resolve_hook_paths(args, config);

    if paths.is_empty() {
        return Ok(());
    }

    for path in paths {
        if let Err(err) = move_file(&path, &category_paths, &download_dir) {
            eprintln!("failed to classify {}: {err}", path.display());
        }
    }

    Ok(())
}

fn run_batch_mode(config: &HashMap<String, String>) -> io::Result<()> {
    let download_dir = get_download_dir(config);
    let category_paths = ensure_directories(&download_dir)?;

    for path in iter_download_files(&download_dir)? {
        if let Err(err) = move_file(&path, &category_paths, &download_dir) {
            eprintln!("failed to classify {}: {err}", path.display());
        }
    }

    let report_path = write_unclassified_report(&download_dir)?;
    println!("wrote report {}", report_path.display());
    Ok(())
}

fn ensure_directories(download_dir: &Path) -> io::Result<HashMap<Category, PathBuf>> {
    let mut category_paths = HashMap::new();

    for &(category, folder_name) in CATEGORY_DIRS {
        let path = download_dir.join(folder_name);
        fs::create_dir_all(&path)?;
        category_paths.insert(category, path);
    }

    if let Some(programs_root) = category_paths.get(&Category::Programs) {
        for &(_, folder_name) in PROGRAM_PLATFORM_DIRS {
            fs::create_dir_all(programs_root.join(folder_name))?;
        }
    }

    Ok(category_paths)
}

fn resolve_hook_paths(args: &[String], config: &HashMap<String, String>) -> Vec<PathBuf> {
    let gid = args.get(1).map(String::as_str).unwrap_or_default();
    let fallback = args.get(3).map(PathBuf::from);

    let mut paths = if gid.is_empty() {
        Vec::new()
    } else {
        get_rpc_files(gid, config).unwrap_or_default()
    };

    if paths.is_empty() {
        if let Some(path) = fallback {
            paths.push(path);
        }
    }

    dedupe_paths(paths)
}

fn dedupe_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut deduped = Vec::new();
    for path in paths {
        if !deduped.iter().any(|seen| seen == &path) {
            deduped.push(path);
        }
    }
    deduped
}

fn get_rpc_files(gid: &str, config: &HashMap<String, String>) -> io::Result<Vec<PathBuf>> {
    let port = config
        .get("rpc-listen-port")
        .map(String::as_str)
        .unwrap_or("6800");
    let secret = config.get("rpc-secret");

    let mut params = Vec::new();
    if let Some(secret) = secret {
        params.push(format!("\"{}\"", json_escape(&format!("token:{secret}"))));
    }
    params.push(format!("\"{}\"", json_escape(gid)));
    params.push("[\"files\"]".to_string());

    let body = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":\"aria2-sort-download\",\"method\":\"aria2.tellStatus\",\"params\":[{}]}}",
        params.join(",")
    );

    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}"))?;
    let request = format!(
        "POST /jsonrpc HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(request.as_bytes())?;
    stream.shutdown(std::net::Shutdown::Write)?;

    let mut response = Vec::new();
    stream.read_to_end(&mut response)?;

    let body_start = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|index| index + 4)
        .unwrap_or(0);
    let payload = String::from_utf8_lossy(&response[body_start..]).into_owned();

    Ok(extract_json_string_values_for_key(&payload, "path")
        .into_iter()
        .map(PathBuf::from)
        .collect())
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::new();
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{0C}' => escaped.push_str("\\f"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => escaped.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => escaped.push(ch),
        }
    }
    escaped
}

fn extract_json_string_values_for_key(input: &str, key: &str) -> Vec<String> {
    let bytes = input.as_bytes();
    let token = format!("\"{key}\"");
    let token_bytes = token.as_bytes();
    let mut index = 0;
    let mut values = Vec::new();

    while index + token_bytes.len() < bytes.len() {
        if &bytes[index..index + token_bytes.len()] != token_bytes {
            index += 1;
            continue;
        }

        let mut cursor = index + token_bytes.len();
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= bytes.len() || bytes[cursor] != b':' {
            index += 1;
            continue;
        }
        cursor += 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= bytes.len() || bytes[cursor] != b'"' {
            index += 1;
            continue;
        }

        if let Some((value, next_index)) = parse_json_string(bytes, cursor) {
            values.push(value);
            index = next_index;
        } else {
            index += 1;
        }
    }

    values
}

fn parse_json_string(bytes: &[u8], start_quote: usize) -> Option<(String, usize)> {
    let mut index = start_quote + 1;
    let mut output = Vec::new();

    while index < bytes.len() {
        match bytes[index] {
            b'"' => return String::from_utf8(output).ok().map(|value| (value, index + 1)),
            b'\\' => {
                index += 1;
                if index >= bytes.len() {
                    return None;
                }
                match bytes[index] {
                    b'"' => output.push(b'"'),
                    b'\\' => output.push(b'\\'),
                    b'/' => output.push(b'/'),
                    b'b' => output.push(0x08),
                    b'f' => output.push(0x0C),
                    b'n' => output.push(b'\n'),
                    b'r' => output.push(b'\r'),
                    b't' => output.push(b'\t'),
                    b'u' => {
                        let (value, next_index) = parse_json_codepoint(bytes, index + 1)?;
                        let mut encoded = [0_u8; 4];
                        output.extend_from_slice(value.encode_utf8(&mut encoded).as_bytes());
                        index = next_index - 1;
                    }
                    _ => return None,
                }
            }
            byte => output.push(byte),
        }
        index += 1;
    }

    None
}

fn parse_json_codepoint(bytes: &[u8], start: usize) -> Option<(char, usize)> {
    let hex = std::str::from_utf8(bytes.get(start..start + 4)?).ok()?;
    let first = u16::from_str_radix(hex, 16).ok()?;
    let mut next_index = start + 4;

    if (0xD800..=0xDBFF).contains(&first)
        && bytes.get(next_index) == Some(&b'\\')
        && bytes.get(next_index + 1) == Some(&b'u')
    {
        let second_hex = std::str::from_utf8(bytes.get(next_index + 2..next_index + 6)?).ok()?;
        let second = u16::from_str_radix(second_hex, 16).ok()?;
        if (0xDC00..=0xDFFF).contains(&second) {
            let high = u32::from(first - 0xD800);
            let low = u32::from(second - 0xDC00);
            let scalar = 0x10000 + ((high << 10) | low);
            next_index += 6;
            return char::from_u32(scalar).map(|value| (value, next_index));
        }
    }

    char::from_u32(u32::from(first)).map(|value| (value, next_index))
}

fn detect_mime(path: &Path) -> Option<String> {
    let output = Command::new("file")
        .arg("--brief")
        .arg("--mime-type")
        .arg("--")
        .arg(path)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let mime = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if mime.is_empty() {
        None
    } else {
        Some(mime)
    }
}

fn choose_category(path: &Path) -> ClassificationResult {
    let lower_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase();

    if let Some(matched) = match_suffix_group(&lower_name, COMPRESSED_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Compressed,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    if let Some(matched) = match_suffix_group(&lower_name, AUDIO_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Audio,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    if let Some(matched) = match_suffix_group(&lower_name, DOCUMENT_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Documents,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    if let Some(matched) = match_suffix_group(&lower_name, IMAGE_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Images,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    if let Some(matched) = match_suffix_group(&lower_name, ISO_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Isos,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    if let Some(matched) = match_suffix_group(&lower_name, SUBTITLE_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Subtitles,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    if let Some(matched) = match_suffix_group(&lower_name, TORRENT_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Torrents,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    if let Some(matched) = match_suffix_group(&lower_name, VIDEO_EXTENSIONS) {
        return ClassificationResult {
            category: Category::Videos,
            matched_by: format!("extension:{matched}"),
            detected_mime: None,
            program_platform: None,
        };
    }

    let mime = detect_mime(path);
    if let Some(mime_value) = mime.as_deref() {
        if mime_value.starts_with("image/") {
            return ClassificationResult {
                category: Category::Images,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
        if mime_value.starts_with("audio/") {
            return ClassificationResult {
                category: Category::Audio,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
        if mime_value.starts_with("video/") {
            return ClassificationResult {
                category: Category::Videos,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
        if mime_value.starts_with("text/") {
            return ClassificationResult {
                category: Category::Documents,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
        if COMPRESSED_MIME_TYPES.contains(&mime_value) {
            return ClassificationResult {
                category: Category::Compressed,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
        if DOCUMENT_MIME_TYPES.contains(&mime_value) {
            return ClassificationResult {
                category: Category::Documents,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
        if ISO_MIME_TYPES.contains(&mime_value) {
            return ClassificationResult {
                category: Category::Isos,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
        if TORRENT_MIME_TYPES.contains(&mime_value) {
            return ClassificationResult {
                category: Category::Torrents,
                matched_by: format!("mime:{mime_value}"),
                detected_mime: mime,
                program_platform: None,
            };
        }
    }

    let (platform, matched_by, ext_match) = detect_program_platform(&lower_name, mime.as_deref());
    if ext_match || platform != ProgramPlatform::Other {
        return ClassificationResult {
            category: Category::Programs,
            matched_by,
            detected_mime: mime,
            program_platform: Some(platform),
        };
    }

    ClassificationResult {
        category: Category::Others,
        matched_by: "fallback".to_string(),
        detected_mime: mime,
        program_platform: None,
    }
}

fn match_suffix_group<'a>(lower_name: &str, suffixes: &'a [&str]) -> Option<&'a str> {
    suffixes
        .iter()
        .copied()
        .find(|suffix| lower_name.ends_with(suffix))
}

fn detect_program_platform(
    lower_name: &str,
    mime: Option<&str>,
) -> (ProgramPlatform, String, bool) {
    for &(extension, platform) in PROGRAM_EXTENSION_PLATFORMS {
        if lower_name.ends_with(extension) {
            return (platform, format!("extension:{extension}"), true);
        }
    }

    if let Some(mime_value) = mime {
        for &(mime_name, platform) in PROGRAM_MIME_PLATFORMS {
            if mime_value == mime_name {
                return (platform, format!("mime:{mime_name}"), false);
            }
        }
    }

    for &(platform, hints) in PROGRAM_NAME_HINTS {
        if hints.iter().any(|hint| lower_name.contains(hint)) {
            return (platform, format!("name:{}", program_platform_key(platform)), false);
        }
    }

    (
        ProgramPlatform::Other,
        "program:unknown-platform".to_string(),
        false,
    )
}

fn program_platform_key(platform: ProgramPlatform) -> &'static str {
    match platform {
        ProgramPlatform::Linux => "linux",
        ProgramPlatform::Windows => "windows",
        ProgramPlatform::Android => "android",
        ProgramPlatform::Ios => "ios",
        ProgramPlatform::HarmonyOs => "harmonyos",
        ProgramPlatform::MacOs => "macos",
        ProgramPlatform::Other => "other",
    }
}

fn destination_dir_for(
    classification: &ClassificationResult,
    category_paths: &HashMap<Category, PathBuf>,
) -> io::Result<PathBuf> {
    match classification.category {
        Category::Programs => {
            let programs_root = category_paths
                .get(&Category::Programs)
                .ok_or_else(|| io::Error::other("missing Programs directory"))?;
            let platform = classification
                .program_platform
                .unwrap_or(ProgramPlatform::Other);
            Ok(programs_root.join(program_dir_name(platform)))
        }
        other => category_paths
            .get(&other)
            .cloned()
            .ok_or_else(|| io::Error::other("missing category directory")),
    }
}

fn program_dir_name(platform: ProgramPlatform) -> &'static str {
    PROGRAM_PLATFORM_DIRS
        .iter()
        .find_map(|(candidate, name)| (*candidate == platform).then_some(*name))
        .unwrap_or("Other")
}

fn move_file(
    path: &Path,
    category_paths: &HashMap<Category, PathBuf>,
    download_dir: &Path,
) -> io::Result<()> {
    if !path.is_file() {
        return Ok(());
    }

    let source = fs::canonicalize(path)?;
    let classification = choose_category(&source);
    let destination_dir = destination_dir_for(&classification, category_paths)?;

    if source.parent() == Some(destination_dir.as_path()) {
        return Ok(());
    }

    let destination = unique_destination(&destination_dir, &file_name_string(&source));
    move_path(&source, &destination)?;
    cleanup_empty_parents(&source, download_dir);
    println!("moved {} -> {}", source.display(), destination.display());
    Ok(())
}

fn file_name_string(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_string()
}

fn unique_destination(destination_dir: &Path, source_name: &str) -> PathBuf {
    let candidate = destination_dir.join(source_name);
    if !candidate.exists() {
        return candidate;
    }

    let suffix = suffix_string_from_name(source_name);
    let base = source_name
        .strip_suffix(&suffix)
        .unwrap_or(source_name)
        .to_string();

    let mut index = 1;
    loop {
        let candidate = destination_dir.join(format!("{base} ({index}){suffix}"));
        if !candidate.exists() {
            return candidate;
        }
        index += 1;
    }
}

fn suffix_string_from_name(name: &str) -> String {
    match name.find('.') {
        Some(index) => name[index..].to_string(),
        None => String::new(),
    }
}

fn move_path(source: &Path, destination: &Path) -> io::Result<()> {
    match fs::rename(source, destination) {
        Ok(()) => Ok(()),
        Err(_) => {
            fs::copy(source, destination)?;
            fs::remove_file(source)?;
            Ok(())
        }
    }
}

fn cleanup_empty_parents(path: &Path, stop_dir: &Path) {
    let boundary = match fs::canonicalize(stop_dir) {
        Ok(boundary) => boundary,
        Err(_) => return,
    };

    let mut current = match path.parent().and_then(|parent| fs::canonicalize(parent).ok()) {
        Some(current) => current,
        None => return,
    };

    while current != boundary && current.starts_with(&boundary) {
        match fs::remove_dir(&current) {
            Ok(()) => {
                if let Some(parent) = current.parent() {
                    current = parent.to_path_buf();
                } else {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn iter_download_files(download_dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    visit_directory(download_dir, &mut files)?;
    files.sort();
    Ok(files)
}

fn visit_directory(path: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(path)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let entry_path = entry.path();
        if entry_path.is_dir() {
            visit_directory(&entry_path, files)?;
            continue;
        }

        let file_name = entry_path.file_name().and_then(|name| name.to_str()).unwrap_or("");
        if file_name.ends_with(".aria2") {
            continue;
        }
        if file_name == UNCLASSIFIED_REPORT_NAME
            && entry_path.parent().is_some_and(|parent| parent.file_name().is_some_and(|name| name == "Others"))
        {
            continue;
        }
        files.push(entry_path);
    }

    Ok(())
}

fn is_uncertain_classification(classification: &ClassificationResult) -> bool {
    (classification.category == Category::Others && classification.matched_by == "fallback")
        || (classification.category == Category::Programs
            && classification.program_platform == Some(ProgramPlatform::Other))
}

fn write_unclassified_report(download_dir: &Path) -> io::Result<PathBuf> {
    let report_path = download_dir.join("Others").join(UNCLASSIFIED_REPORT_NAME);
    let mut uncertain = Vec::new();

    for path in iter_download_files(download_dir)? {
        let classification = choose_category(&path);
        if is_uncertain_classification(&classification) {
            uncertain.push((path, classification));
        }
    }

    let mut lines = vec![
        "Download classification report".to_string(),
        format!("download_dir={}", download_dir.display()),
        format!("uncertain_file_count={}", uncertain.len()),
        String::new(),
    ];

    if uncertain.is_empty() {
        lines.push("No uncertain file types found.".to_string());
    } else {
        for (path, classification) in uncertain {
            let suffix = {
                let suffix = suffix_string_from_name(&file_name_string(&path));
                if suffix.is_empty() {
                    "(no extension)".to_string()
                } else {
                    suffix
                }
            };
            let mime = classification
                .detected_mime
                .unwrap_or_else(|| "unknown".to_string());
            let platform = classification
                .program_platform
                .map(program_platform_key)
                .unwrap_or("-");
            lines.push(format!(
                "{}\text={}\tmime={}\tplatform={}\tmatched_by={}\tlocation={}",
                file_name_string(&path),
                suffix,
                mime,
                platform,
                classification.matched_by,
                path.display()
            ));
        }
    }

    fs::write(&report_path, format!("{}\n", lines.join("\n")))?;
    Ok(report_path)
}
