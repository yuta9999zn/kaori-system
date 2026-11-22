//! Ghi log có cấu trúc: mỗi sự kiện là MỘT dòng JSON.
//!
//! Vì sao tự viết lớp ghi thay vì dùng định dạng JSON có sẵn:
//!
//! 1. **Lược đồ ổn định.** Mọi dòng có cùng các trường gốc (`ts`, `level`,
//!    `event`, `service`, `env`, `version`, `cell`), nên truy vấn log không phụ
//!    thuộc vào chỗ phát sinh.
//! 2. **Ngữ cảnh request tự đi theo.** Trường của span bao ngoài (`request_id`,
//!    `trace_id`, `tenant_id`, `route`…) được gộp vào mọi dòng log bên trong.
//!    Người viết handler không phải truyền tay (K-19).
//! 3. **Che thông tin nhạy cảm ở một chỗ** (K-5). Trường mang tên nhạy cảm bị
//!    thay bằng `[redacted]`; email, số điện thoại, token nằm lẫn trong chuỗi
//!    bị thay bằng nhãn. Không dựa vào kỷ luật của từng lời gọi log.

use std::fmt;
use std::io::Write;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{Layer, Registry};

/// Các trường có mặt ở mọi dòng log của một tiến trình.
#[derive(Debug, Clone)]
pub struct LogContext {
    pub service: String,
    /// `local`, `staging`, `production`.
    pub env: String,
    pub version: String,
    /// Cụm triển khai (vùng + ngăn) đang phục vụ, ví dụ `apne1-a`.
    pub cell: String,
}

impl LogContext {
    /// Đọc từ biến môi trường; thiếu thì dùng giá trị của máy lập trình.
    pub fn from_env(service: &str, version: &str) -> Self {
        let get = |k: &str, d: &str| {
            std::env::var(k)
                .ok()
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| d.to_string())
        };
        LogContext {
            service: service.to_string(),
            env: get("KAORI_ENV", "local"),
            version: version.to_string(),
            cell: get("KAORI_CELL", "local"),
        }
    }
}

const REDACTED: &str = "[redacted]";

/// Tên trường (hoặc một đoạn của tên, tách theo `_` `.` `-`) coi là nhạy cảm.
const SENSITIVE_PARTS: [&str; 12] = [
    "password",
    "passwd",
    "secret",
    "token",
    "authorization",
    "cookie",
    "credential",
    "credentials",
    "otp",
    "apikey",
    "jwt",
    "signature",
];
const SENSITIVE_SUBSTR: [&str; 4] = ["api_key", "access_key", "private_key", "mfa_code"];

/// Tên trường này có phải chứa bí mật không. `tokens_used` thì không (đếm số
/// token của LLM), `refresh_token` thì có.
pub fn is_sensitive_key(key: &str) -> bool {
    let k = key.to_ascii_lowercase().replace(['-', '.'], "_");
    SENSITIVE_SUBSTR.iter().any(|s| k.contains(s))
        || k.split(['_', '.', '-']).any(|part| SENSITIVE_PARTS.contains(&part))
}

fn patterns() -> &'static [(Regex, &'static str)] {
    static P: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    P.get_or_init(|| {
        [
            (r"(?i)\bbearer\s+[A-Za-z0-9._~+/=-]{8,}", "Bearer [redacted]"),
            (r"\beyJ[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{6,}\.[A-Za-z0-9_-]{6,}", "[jwt]"),
            (
                r"(?i)\b(password|passwd|secret|api[_-]?key|token)\s*[=:]\s*[^\s,;&]+",
                "$1=[redacted]",
            ),
            (r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}", "[email]"),
            (r"(?:\+84|\b0)\d{9}\b", "[phone]"),
        ]
        .into_iter()
        .filter_map(|(re, rep)| Regex::new(re).ok().map(|r| (r, rep)))
        .collect()
    })
}

/// Thay bí mật và thông tin cá nhân nằm lẫn trong một chuỗi bằng nhãn.
pub fn scrub(text: &str) -> String {
    let mut out = text.to_string();
    for (re, rep) in patterns() {
        if re.is_match(&out) {
            out = re.replace_all(&out, *rep).into_owned();
        }
    }
    out
}

#[derive(Default)]
struct Fields(Map<String, Value>);

impl Fields {
    fn put(&mut self, field: &Field, value: Value) {
        let name = field.name();
        let value = if is_sensitive_key(name) {
            Value::String(REDACTED.to_string())
        } else {
            match value {
                Value::String(s) => Value::String(scrub(&s)),
                other => other,
            }
        };
        self.0.insert(name.to_string(), value);
    }
}

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.put(field, Value::String(value.to_string()));
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.put(field, Value::from(value));
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.put(field, Value::from(value));
    }
    fn record_bool(&mut self, field: &Field, value: bool) {
        self.put(field, Value::from(value));
    }
    fn record_f64(&mut self, field: &Field, value: f64) {
        self.put(field, Value::from(value));
    }
    fn record_error(&mut self, field: &Field, value: &(dyn std::error::Error + 'static)) {
        self.put(field, Value::String(value.to_string()));
    }
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.put(field, Value::String(format!("{value:?}")));
    }
}

/// Lớp `tracing` ghi mỗi sự kiện thành một dòng JSON.
pub struct JsonLogLayer<W> {
    ctx: LogContext,
    min_level: Level,
    make_writer: W,
}

impl<W> JsonLogLayer<W> {
    pub fn new(ctx: LogContext, min_level: Level, make_writer: W) -> Self {
        JsonLogLayer {
            ctx,
            min_level,
            make_writer,
        }
    }
}

impl<S, W> Layer<S> for JsonLogLayer<W>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    W: for<'a> MakeWriter<'a> + 'static,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(id) {
            let mut fields = Fields::default();
            attrs.record(&mut fields);
            span.extensions_mut().insert(fields);
        }
    }

    fn on_record(&self, id: &Id, values: &Record<'_>, ctx: Context<'_, S>) {
        if let Some(span) = ctx.span(id) {
            let mut ext = span.extensions_mut();
            if let Some(fields) = ext.get_mut::<Fields>() {
                values.record(fields);
            }
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let meta = event.metadata();
        // tracing: mức nghiêm trọng hơn thì "nhỏ" hơn (ERROR < WARN < INFO).
        if *meta.level() > self.min_level {
            return;
        }
        let mut line = Map::new();
        line.insert(
            "ts".into(),
            Value::String(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)),
        );
        line.insert(
            "level".into(),
            Value::String(meta.level().as_str().to_ascii_lowercase()),
        );
        line.insert("service".into(), Value::String(self.ctx.service.clone()));
        line.insert("env".into(), Value::String(self.ctx.env.clone()));
        line.insert("version".into(), Value::String(self.ctx.version.clone()));
        line.insert("cell".into(), Value::String(self.ctx.cell.clone()));
        line.insert("target".into(), Value::String(meta.target().to_string()));

        // Ngữ cảnh: span ngoài cùng trước, span trong ghi đè span ngoài.
        if let Some(scope) = ctx.event_scope(event) {
            for span in scope.from_root() {
                if let Some(fields) = span.extensions().get::<Fields>() {
                    for (k, v) in &fields.0 {
                        line.insert(k.clone(), v.clone());
                    }
                }
            }
        }

        let mut fields = Fields::default();
        event.record(&mut fields);
        for (k, v) in fields.0 {
            // Thông điệp của sự kiện là tên sự kiện: `miền.hành_động.kết_quả`.
            line.insert(if k == "message" { "event".to_string() } else { k }, v);
        }

        if let Ok(mut text) = serde_json::to_string(&Value::Object(line)) {
            text.push('\n');
            let mut w = self.make_writer.make_writer();
            // Ghi log hỏng không được làm hỏng request.
            let _ = w.write_all(text.as_bytes());
        }
    }
}

/// Mức log tối thiểu từ `KAORI_LOG_LEVEL` (`error`, `warn`, `info`, `debug`, `trace`). Mặc định `info`.
pub fn level_from_env() -> Level {
    match std::env::var("KAORI_LOG_LEVEL")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "error" => Level::ERROR,
        "warn" => Level::WARN,
        "debug" => Level::DEBUG,
        "trace" => Level::TRACE,
        _ => Level::INFO,
    }
}

/// Bộ ghi log JSON ra `stdout` cho một tiến trình. Nền tảng chạy (ECS,
/// Kubernetes, Docker) thu `stdout`; ứng dụng không tự quản tệp log.
pub fn subscriber<W>(ctx: LogContext, min_level: Level, make_writer: W) -> impl Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    Registry::default().with(JsonLogLayer::new(ctx, min_level, make_writer))
}

/// Cài bộ ghi log làm mặc định toàn tiến trình. Gọi một lần ở `main`.
pub fn init(ctx: LogContext) {
    let sub = subscriber(ctx, level_from_env(), std::io::stdout);
    // Đã có bộ ghi (ví dụ trong kiểm thử) thì giữ bộ đang có.
    let _ = tracing::subscriber::set_global_default(sub);
}

/// Bắt log trong kiểm thử.
///
/// Mỗi kiểm thử đặt bộ ghi log riêng theo luồng (`set_default`) là cách dễ
/// nghĩ ra nhưng chập chờn khi nhiều kiểm thử chạy song song: `tracing` ghi
/// nhớ "điểm ghi log này có ai nghe không" cho cả tiến trình, nên một kiểm thử
/// có thể không nhận được sự kiện nào. Ở đây có MỘT bộ ghi toàn cục, cài một
/// lần; nó ghi vào bộ đệm của luồng đang chạy. Kiểm thử chạy trên runtime một
/// luồng (mặc định của `#[tokio::test]`) nên mọi sự kiện của nó nằm trên cùng luồng.
pub mod capture {
    use std::cell::RefCell;
    use std::io::Write;
    use std::sync::{Arc, Mutex, OnceLock};

    use serde_json::Value;
    use tracing::Level;

    use super::{subscriber, LogContext};

    type Buf = Arc<Mutex<Vec<u8>>>;

    thread_local! {
        static CURRENT: RefCell<Option<Buf>> = const { RefCell::new(None) };
    }

    struct ThreadWriter;

    impl Write for ThreadWriter {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            CURRENT.with(|c| {
                if let Some(buf) = c.borrow().as_ref() {
                    if let Ok(mut b) = buf.lock() {
                        b.extend_from_slice(data);
                    }
                }
            });
            Ok(data.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn install() {
        static ONCE: OnceLock<()> = OnceLock::new();
        ONCE.get_or_init(|| {
            let ctx = LogContext {
                service: "kaori-test".into(),
                env: "test".into(),
                version: "0".into(),
                cell: "t".into(),
            };
            let _ = tracing::subscriber::set_global_default(subscriber(ctx, Level::INFO, || ThreadWriter));
        });
    }

    /// Bắt đầu bắt log của luồng hiện tại; dừng khi `Capture` bị huỷ.
    pub struct Capture {
        buf: Buf,
    }

    pub fn start() -> Capture {
        install();
        let buf: Buf = Arc::new(Mutex::new(Vec::new()));
        CURRENT.with(|c| *c.borrow_mut() = Some(buf.clone()));
        Capture { buf }
    }

    impl Capture {
        /// Các dòng log đã bắt, mỗi dòng một đối tượng JSON.
        pub fn lines(&self) -> Vec<Value> {
            let raw = self.buf.lock().map(|b| b.clone()).unwrap_or_default();
            String::from_utf8_lossy(&raw)
                .lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        }
    }

    impl Drop for Capture {
        fn drop(&mut self) {
            CURRENT.with(|c| *c.borrow_mut() = None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Buf(Arc<Mutex<Vec<u8>>>);

    impl Write for Buf {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            if let Ok(mut b) = self.0.lock() {
                b.extend_from_slice(data);
            }
            Ok(data.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Buf {
        fn lines(&self) -> Vec<Value> {
            let raw = self.0.lock().map(|b| b.clone()).unwrap_or_default();
            String::from_utf8_lossy(&raw)
                .lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        }
    }

    fn capture(level: Level, f: impl FnOnce()) -> Vec<Value> {
        let buf = Buf::default();
        let writer = buf.clone();
        let ctx = LogContext {
            service: "kaori-test".into(),
            env: "test".into(),
            version: "0.0.1".into(),
            cell: "t-1".into(),
        };
        let sub = subscriber(ctx, level, move || writer.clone());
        tracing::subscriber::with_default(sub, f);
        buf.lines()
    }

    #[test]
    fn every_line_is_json_with_the_root_fields() {
        let lines = capture(Level::INFO, || tracing::info!(rows = 42, "pipeline.clean.done"));
        assert_eq!(lines.len(), 1);
        let l = &lines[0];
        assert_eq!(l["event"], "pipeline.clean.done");
        assert_eq!(l["level"], "info");
        assert_eq!(l["service"], "kaori-test");
        assert_eq!(l["env"], "test");
        assert_eq!(l["version"], "0.0.1");
        assert_eq!(l["cell"], "t-1");
        assert_eq!(l["rows"], 42);
        assert!(l["ts"].as_str().is_some_and(|t| t.ends_with('Z')));
    }

    #[test]
    fn span_context_reaches_every_event_inside_it() {
        let lines = capture(Level::INFO, || {
            let span = tracing::info_span!("request", request_id = "r-1", tenant_id = tracing::field::Empty);
            let _g = span.enter();
            span.record("tenant_id", "t-9");
            tracing::info!("db.query.done");
            tracing::warn!(attempt = 2, "llm.call.retry");
        });
        assert_eq!(lines.len(), 2);
        for l in &lines {
            assert_eq!(l["request_id"], "r-1");
            assert_eq!(l["tenant_id"], "t-9");
        }
        assert_eq!(lines[1]["attempt"], 2);
    }

    #[test]
    fn sensitive_field_names_are_redacted() {
        let lines = capture(Level::INFO, || {
            tracing::info!(
                password = "hunter2",
                refresh_token = "abc.def",
                tokens_used = 120,
                user = "an",
                "auth.login.attempt"
            )
        });
        let l = &lines[0];
        assert_eq!(l["password"], REDACTED);
        assert_eq!(l["refresh_token"], REDACTED);
        assert_eq!(l["tokens_used"], 120);
        assert_eq!(l["user"], "an");
    }

    #[test]
    fn secrets_and_pii_inside_strings_are_scrubbed() {
        let lines = capture(Level::INFO, || {
            tracing::error!(
                cause = "call failed: Authorization: Bearer abcDEF123456.xyz for nguyen.an@example.com phone 0912345678 password=hunter2",
                "llm.call.failed"
            )
        });
        let cause = lines[0]["cause"].as_str().unwrap_or_default();
        assert!(!cause.contains("abcDEF123456"));
        assert!(!cause.contains("nguyen.an@example.com"));
        assert!(!cause.contains("0912345678"));
        assert!(!cause.contains("hunter2"));
        assert!(cause.contains("[email]") && cause.contains("[phone]") && cause.contains("[redacted]"));
    }

    #[test]
    fn events_below_the_minimum_level_are_dropped() {
        let lines = capture(Level::WARN, || {
            tracing::info!("noise");
            tracing::warn!("kept");
            tracing::error!("kept.too");
        });
        let events: Vec<&str> = lines.iter().filter_map(|l| l["event"].as_str()).collect();
        assert_eq!(events, vec!["kept", "kept.too"]);
    }

    #[test]
    fn key_sensitivity_rules() {
        for k in [
            "password",
            "user.password",
            "api_key",
            "x-api-key",
            "authorization",
            "set_cookie",
            "refresh_token",
            "mfa_code",
        ] {
            assert!(is_sensitive_key(k), "{k} phải bị che");
        }
        for k in ["tokens_used", "tenant_id", "route", "status", "secretary"] {
            assert!(!is_sensitive_key(k), "{k} không được che");
        }
    }
}
