//! Quét mã nguồn của một crate module (bất biến N3, PLAN-RIVALS D35): mẫu cấm
//! trong `src/**/*.rs` và `migrations/*.sql`, phụ thuộc cấm trong `Cargo.toml`,
//! và `build.rs`. Đây là lưới bắt lỗi vô ý ở CI, không phải ranh giới bảo mật:
//! ranh giới là kiểu (`ModuleState` chỉ có `Db` của tenant, `ModuleService`
//! niêm phong) và vai cơ sở dữ liệu. Ai cố lách thì được rà ở PR.

use std::path::{Path, PathBuf};

/// Mẫu cấm trong mã Rust của module. So trên mã đã bỏ chú thích (`//`, `/* */`,
/// kể cả chú thích tài liệu) nhưng giữ nguyên chuỗi: câu SQL trong chuỗi vẫn bị quét.
const FORBIDDEN_RUST: &[(&str, &str)] = &[
    ("set_config", "tự đặt biến của phiên"),
    ("app.enterprise_scope", "tự đặt phạm vi pháp nhân"),
    ("app.workspace_id", "tự đặt workspace"),
    ("app.is_admin", "tự bật cờ quản trị"),
    (
        "TenantContext::",
        "tự dựng ngữ cảnh tenant (chỉ lấy từ `auth.tenant()`)",
    ),
    ("AdminGrant", "quyền quản trị"),
    ("PgQueue", "hàng đợi xuyên tenant"),
    ("SET LOCAL", "tự đặt biến của phiên"),
    ("search_path", "đổi search_path"),
    (
        "SecretStore",
        "kho bí mật (chứa cả chuỗi kết nối quản trị): module nhận bộ nối đã dựng qua `ModuleState::service`",
    ),
    ("EnvSecrets", "kho bí mật"),
    ("MemorySecrets", "kho bí mật"),
    ("secrets::", "kho bí mật"),
    ("Db::connect", "tự mở kết nối cơ sở dữ liệu"),
    ("::connect", "tự mở kết nối"),
    ("PgPool", "tự mở kết nối cơ sở dữ liệu"),
    ("reqwest", "gọi mạng trực tiếp: dùng cổng trong `kaori-infra`"),
    ("std::net", "gọi mạng trực tiếp: dùng cổng trong `kaori-infra`"),
    ("tokio::net", "gọi mạng trực tiếp: dùng cổng trong `kaori-infra`"),
    ("TcpStream", "gọi mạng trực tiếp: dùng cổng trong `kaori-infra`"),
    ("UdpSocket", "gọi mạng trực tiếp: dùng cổng trong `kaori-infra`"),
    (
        "OpenMeteo",
        "tự dựng bộ nối: `kaori-server` dựng và trao qua `ModuleState::service`",
    ),
    ("from_config", "tự dựng bộ nối từ cấu hình: việc của `kaori-server`"),
    (
        "std::env",
        "đọc biến môi trường: cấu hình có kiểu do `kaori-server` đọc",
    ),
    (
        "env::var",
        "đọc biến môi trường: cấu hình có kiểu do `kaori-server` đọc",
    ),
    ("option_env!", "đọc biến môi trường lúc biên dịch"),
    ("std::fs", "đọc ghi tệp trực tiếp: dùng cổng `ObjectStore`"),
    ("tokio::fs", "đọc ghi tệp trực tiếp: dùng cổng `ObjectStore`"),
    ("process::Command", "chạy tiến trình ngoài"),
    ("#[path", "nạp mã ngoài `src` (ngoài tầm quét)"),
    ("include!", "nạp mã ngoài tầm quét"),
    ("include_str!", "nhúng tệp lúc biên dịch"),
    ("include_bytes!", "nhúng tệp lúc biên dịch"),
    (
        "kaori_infra::*",
        "nhập cả `kaori_infra` bằng `*`: không thấy được thứ gì được dùng",
    ),
];

/// Mẫu cấm trong migration SQL của module (so không phân biệt hoa thường, bỏ chú thích `--`).
const FORBIDDEN_SQL: &[(&str, &str)] = &[
    ("security definer", "hàm chạy bằng quyền chủ, vượt RLS"),
    ("bypassrls", "vượt RLS"),
    ("disable row level security", "tắt RLS"),
    ("no force row level security", "nới RLS"),
    ("search_path", "đổi search_path"),
    ("create schema", "tạo schema riêng (ngoài tầm kiểm của testkit)"),
    ("create role", "tạo vai"),
    ("alter role", "đổi vai"),
    ("grant kaori_admin", "trao vai quản trị"),
    ("set role", "đổi vai"),
    ("session authorization", "đổi người dùng của phiên"),
    ("set_config", "tự đặt biến của phiên"),
];

/// Crate gọi mạng: module không phụ thuộc trực tiếp, dùng cổng trong `kaori-infra`.
const FORBIDDEN_DEPS: &[&str] = &[
    "reqwest",
    "hyper",
    "hyper-util",
    "ureq",
    "surf",
    "isahc",
    "curl",
    "attohttpc",
    "awc",
    "tokio-postgres",
    "postgres",
    "aws-sdk-secretsmanager",
    "aws-config",
];

/// Quét mã nguồn của một crate module (`env!("CARGO_MANIFEST_DIR")`). Trả danh
/// sách vi phạm `tệp:dòng: lý do`.
pub fn check_source(crate_dir: &str) -> Vec<String> {
    let dir = Path::new(crate_dir);
    let mut bad = Vec::new();
    let mut files = Vec::new();
    collect(&dir.join("src"), "rs", &mut files);
    collect(&dir.join("migrations"), "sql", &mut files);
    let qualified = regex::Regex::new(
        r"(?i)\b(create|alter|drop)\s+(or\s+replace\s+)?(table|view|function|policy|index|trigger|materialized\s+view)\s+(if\s+(not\s+)?exists\s+)?\w+\s*\.",
    );
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            bad.push(format!("{}: không đọc được", f.display()));
            continue;
        };
        let sql = f.extension().is_some_and(|e| e == "sql");
        let code = if sql {
            text.to_lowercase()
        } else {
            strip_rust_comments(&text)
        };
        for (n, line) in code.lines().enumerate() {
            let line = if sql {
                line.split("--").next().unwrap_or("")
            } else {
                line
            };
            let rules = if sql { FORBIDDEN_SQL } else { FORBIDDEN_RUST };
            for (pat, why) in rules {
                if line.contains(pat) {
                    bad.push(format!("{}:{}: `{pat}`: {why}", f.display(), n + 1));
                }
            }
            if sql && qualified.as_ref().is_ok_and(|r| r.is_match(line)) {
                bad.push(format!(
                    "{}:{}: tên đối tượng có schema đứng trước: chỉ tạo trong schema hiện hành",
                    f.display(),
                    n + 1
                ));
            }
        }
    }
    if dir.join("build.rs").exists() {
        bad.push(format!(
            "{}: module không có build.rs (mã chạy lúc biên dịch, ngoài tầm quét)",
            dir.join("build.rs").display()
        ));
    }
    bad.extend(check_manifest(&dir.join("Cargo.toml")));
    bad
}

/// `Cargo.toml` của module: không phụ thuộc crate gọi mạng, không đổi tên phụ
/// thuộc (`package =`), không lấy từ git, đường dẫn chỉ tới crate nền
/// (`../../crates/kaori-*`), không `build =`, đích biên dịch (`[lib] path`…) không
/// trỏ ra ngoài thư mục của module.
fn check_manifest(path: &Path) -> Vec<String> {
    let mut bad = Vec::new();
    let Ok(text) = std::fs::read_to_string(path) else {
        return vec![format!("{}: không đọc được", path.display())];
    };
    let mut section = String::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        let at = |why: &str| format!("{}:{}: {why}", path.display(), n + 1);
        if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']').trim().to_string();
            if section.starts_with("dependencies.") || section.starts_with("target.") {
                bad.push(at(
                    "khai phụ thuộc theo bảng con hay theo nền tảng: khai một dòng trong [dependencies]",
                ));
            }
            continue;
        }
        if section == "package" && line.starts_with("build") {
            bad.push(at("module không có build script"));
        }
        if matches!(section.as_str(), "lib" | "bin" | "test" | "bench" | "example") {
            if let Some((key, value)) = line.split_once('=') {
                let value = value.trim().trim_matches('"');
                if key.trim() == "path" && (value.contains("..") || value.starts_with('/') || value.contains(':')) {
                    bad.push(at("đích biên dịch trỏ ra ngoài thư mục của module (ngoài tầm quét)"));
                }
            }
            continue;
        }
        if !matches!(
            section.as_str(),
            "dependencies" | "dev-dependencies" | "build-dependencies"
        ) {
            continue;
        }
        if section == "build-dependencies" {
            bad.push(at("module không có build script"));
        }
        let Some((name, spec)) = line.split_once('=') else {
            continue;
        };
        let name = name.trim().trim_matches('"');
        let name = name.split('.').next().unwrap_or(name);
        if section == "dependencies" && FORBIDDEN_DEPS.contains(&name) {
            bad.push(at(&format!(
                "phụ thuộc `{name}`: gọi mạng trực tiếp, dùng cổng trong `kaori-infra`"
            )));
        }
        if has_key(spec, "package") {
            bad.push(at(&format!("phụ thuộc `{name}` đổi tên (`package =`)")));
        }
        if has_key(spec, "git") {
            bad.push(at(&format!("phụ thuộc `{name}` lấy từ git")));
        }
        if has_key(spec, "path") {
            let p = spec.split("path").nth(1).unwrap_or("");
            let p = p.trim_start_matches([' ', '=']).trim_start_matches('"');
            if !p.starts_with("../../crates/kaori-") {
                bad.push(at(&format!("phụ thuộc `{name}` theo đường dẫn ngoài crate nền")));
            }
        }
    }
    bad
}

/// Thay chú thích Rust bằng dấu cách (giữ xuống dòng để số dòng không đổi), giữ
/// nguyên chuỗi, chuỗi thô (`r#"…"#`) và ký tự (`'"'`). `"https://…"` không bị cắt.
fn strip_rust_comments(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let blank = |out: &mut String, ch: char| out.push(if ch == '\n' { '\n' } else { ' ' });
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied();
        match c[i] {
            '/' if next == Some('/') => {
                while i < c.len() && c[i] != '\n' {
                    blank(&mut out, c[i]);
                    i += 1;
                }
            }
            '/' if next == Some('*') => {
                let mut depth = 0usize;
                while i < c.len() {
                    if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                        depth += 1;
                        out.push_str("  ");
                        i += 2;
                    } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                        depth -= 1;
                        out.push_str("  ");
                        i += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        blank(&mut out, c[i]);
                        i += 1;
                    }
                }
            }
            'r' if (next == Some('"') || next == Some('#')) && raw_prefix(&c, i) => {
                // Chuỗi thô: r"…", r#"…"#, r##"…"##.
                let mut j = i + 1;
                let mut hashes = 0;
                while c.get(j) == Some(&'#') {
                    hashes += 1;
                    j += 1;
                }
                if c.get(j) != Some(&'"') {
                    out.push(c[i]);
                    i += 1;
                    continue;
                }
                let end: String = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
                let body_start = j + 1;
                let rest: String = c[body_start..].iter().collect();
                let stop = rest.find(&end).map_or(c.len(), |k| {
                    body_start + rest[..k].chars().count() + end.chars().count()
                });
                out.extend(&c[i..stop]);
                i = stop;
            }
            '"' => {
                out.push('"');
                i += 1;
                while i < c.len() {
                    out.push(c[i]);
                    if c[i] == '\\' {
                        if let Some(&e) = c.get(i + 1) {
                            out.push(e);
                        }
                        i += 2;
                        continue;
                    }
                    i += 1;
                    if c[i - 1] == '"' {
                        break;
                    }
                }
            }
            '\'' => {
                // Ký tự ('x', '\n', '"') hay vòng đời ('a): chép nguyên, không mở chuỗi.
                let len = if next == Some('\\') {
                    c.get(i + 3..)
                        .and_then(|r| r.iter().position(|&x| x == '\''))
                        .map_or(1, |k| k + 4)
                } else if c.get(i + 2) == Some(&'\'') {
                    3
                } else {
                    1
                };
                let stop = (i + len).min(c.len());
                out.extend(&c[i..stop]);
                i = stop;
            }
            ch => {
                out.push(ch);
                i += 1;
            }
        }
    }
    out
}

/// `r` ở `i` mở chuỗi thô (`r"`, `br"`), không phải đuôi của một tên (`xr"`).
fn raw_prefix(c: &[char], i: usize) -> bool {
    let ident = |k: Option<usize>| {
        k.and_then(|k| c.get(k))
            .is_some_and(|p| p.is_alphanumeric() || *p == '_')
    };
    let before = i.checked_sub(1);
    !ident(before) || (before.and_then(|k| c.get(k)) == Some(&'b') && !ident(i.checked_sub(2)))
}

/// `key =` là một khoá của bảng nội tuyến TOML (`{ key = … }`), không phải chữ trong giá trị.
fn has_key(spec: &str, key: &str) -> bool {
    regex::Regex::new(&format!(r"(^|[{{,\s]){key}\s*=")).is_ok_and(|r| r.is_match(spec))
}

fn collect(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dựng một crate module giả trong thư mục tạm, quét, rồi xoá.
    fn scan(files: &[(&str, &str)]) -> Vec<String> {
        let dir = std::env::temp_dir().join(format!("kaori-scan-{}", uuid::Uuid::now_v7()));
        for (name, body) in files {
            let p = dir.join(name);
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&p, body);
        }
        let out = check_source(&dir.to_string_lossy());
        let _ = std::fs::remove_dir_all(&dir);
        out
    }

    const MANIFEST: &str = r#"[package]
name = "kaori-mod-x"

[dependencies]
kaori-core = { path = "../../crates/kaori-core" }
sqlx.workspace = true
"#;

    #[test]
    fn a_clean_module_passes_and_comments_do_not_count() {
        let src = r##"//! Nói về SecretStore trong tài liệu thì được.
/* khối chú thích: std::env::var("X") */
const URL: &str = "https://example.com/a"; // reqwest trong chú thích
const Q: &str = r#"SELECT 1 -- "không phải chuỗi đóng" "#;
const C: char = '"';
fn f<'a>(x: &'a str) -> &'a str { x }
"##;
        assert_eq!(
            scan(&[("Cargo.toml", MANIFEST), ("src/lib.rs", src)]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn code_after_a_url_or_inside_a_string_is_still_scanned() {
        let src = "const U: &str = \"https://x\"; type S = dyn kaori_infra::SecretStore;\n\
                   const Q: &str = \"SELECT set_config('app.is_admin', 'on', true)\";\n";
        let bad = scan(&[("Cargo.toml", MANIFEST), ("src/lib.rs", src)]);
        assert!(
            bad.iter().any(|b| b.contains("lib.rs:1:") && b.contains("SecretStore")),
            "{bad:?}"
        );
        assert!(
            bad.iter().any(|b| b.contains("lib.rs:2:") && b.contains("set_config")),
            "{bad:?}"
        );
    }

    #[test]
    fn network_env_and_self_built_adapters_are_refused() {
        for (code, pat) in [
            ("use std::env; fn f() { let _ = env::var(\"K\"); }", "env::var"),
            ("use std::net::TcpStream;", "std::net"),
            ("use tokio::net::TcpStream;", "tokio::net"),
            ("use kaori_infra::*;", "kaori_infra::*"),
            ("let w = OpenMeteo::new(cfg);", "OpenMeteo"),
            ("let w = weather::from_config(None, None);", "from_config"),
            ("let p = sqlx::PgPool::connect(url);", "PgPool"),
            ("let s = kaori_infra::MemorySecrets::default();", "MemorySecrets"),
            ("let _ = std::fs::read(\"/etc/passwd\");", "std::fs"),
            ("let _ = tokio::fs::read(p).await;", "tokio::fs"),
            ("let _ = std::process::Command::new(\"sh\");", "process::Command"),
            ("#[path = \"../../x.rs\"] mod x;", "#[path"),
            ("include!(\"../../x.rs\");", "include!"),
            ("const K: &str = include_str!(\"/etc/hosts\");", "include_str!"),
        ] {
            let bad = scan(&[("Cargo.toml", MANIFEST), ("src/lib.rs", code)]);
            assert!(bad.iter().any(|b| b.contains(pat)), "{code}: {bad:?}");
        }
    }

    #[test]
    fn the_manifest_and_build_script_are_checked() {
        let manifest = r#"[package]
name = "kaori-mod-x"
build = "gen.rs"

[dependencies]
reqwest = "0.12"
http = { package = "reqwest", version = "0.12" }
kaori-core = { path = "../../crates/kaori-core" }
evil = { path = "../../../evil" }
other = { git = "https://example.com/other" }

[build-dependencies]
cc = "1"

[lib]
path = "../../crates/kaori-core/src/lib.rs"
"#;
        let bad = scan(&[
            ("Cargo.toml", manifest),
            ("build.rs", "fn main() {}"),
            ("src/lib.rs", ""),
        ]);
        for want in [
            "Cargo.toml:3:",
            "phụ thuộc `reqwest`",
            "`http` đổi tên",
            "`evil` theo đường dẫn",
            "`other` lấy từ git",
            "Cargo.toml:13:",
            "Cargo.toml:16: đích biên dịch",
            "build.rs",
        ] {
            assert!(bad.iter().any(|b| b.contains(want)), "thiếu {want}: {bad:#?}");
        }
        assert!(!bad.iter().any(|b| b.contains("kaori-core")), "{bad:#?}");
    }

    #[test]
    fn sql_comments_are_skipped_but_statements_are_scanned_case_insensitively() {
        let sql = "-- security definer trong chú thích\nCREATE FUNCTION f() RETURNS int SECURITY DEFINER AS $$ SELECT 1 $$;\n\
                   CREATE TABLE public.x (id int);\n";
        let bad = scan(&[("Cargo.toml", MANIFEST), ("migrations/0001_x.sql", sql)]);
        assert_eq!(bad.len(), 2, "{bad:#?}");
        assert!(bad[0].contains(":2:") && bad[1].contains(":3:"), "{bad:#?}");
    }
}
