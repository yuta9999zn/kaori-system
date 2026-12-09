//! Kiểm hợp đồng: so request và phản hồi thật với đặc tả OpenAPI.
//!
//! Dùng trong kiểm thử (bật bằng feature `contract`). Bộ trợ giúp gọi API của
//! kiểm thử chuyển mọi cặp request/phản hồi qua đây, nên đặc tả lệch mã (thiếu
//! trường, thừa trường, sai kiểu, mã trạng thái hay tham số chưa khai, sai
//! `Content-Type`) làm kiểm thử đỏ, thay vì lọt sang kiểu TypeScript của giao diện.
//!
//! Kiểm một tập con của JSON Schema đủ cho đặc tả utoipa sinh ra: `$ref`,
//! `type` (kể cả `["string", "null"]`), `properties`, `required`,
//! `additionalProperties`, `items`, `enum`, `allOf`, `oneOf`/`anyOf` (cần ít
//! nhất một nhánh khớp), `minimum`, `maximum`, `minLength`, `maxLength`, định
//! dạng `uuid` và `date-time`. Chưa kiểm `pattern`.
//!
//! Đối tượng có khai trường (hoặc khai `type: object` không trường nào) thì
//! không được có trường lạ: trường thừa trong phản hồi là trường giao diện
//! không biết tới. Với `allOf`, trường lạ được kiểm một lần trên hợp các nhánh.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

/// Đặc tả đã nạp, sẵn để kiểm.
pub struct Contract {
    spec: Value,
}

/// Cách kiểm trường lạ của một đối tượng.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Trường không khai là lỗi.
    Closed,
    /// Nhánh con của `allOf`: chỉ kiểm trường đã khai; tầng hợp kiểm trường lạ.
    Branch,
}

impl Contract {
    pub fn new(api: &utoipa::openapi::OpenApi) -> Result<Self, String> {
        let spec = serde_json::to_value(api).map_err(|e| format!("không tuần tự hoá được đặc tả: {e}"))?;
        if !spec["paths"].is_object() {
            return Err("đặc tả không có `paths`".into());
        }
        Ok(Contract { spec })
    }

    /// Phản hồi `status` của `method path`, kèm `Content-Type` và thân (null khi không có thân).
    pub fn check_response(
        &self,
        method: &str,
        path: &str,
        status: u16,
        content_type: Option<&str>,
        body: &Value,
    ) -> Result<(), String> {
        let (tpl, op) = self.operation(method, path)?;
        let at = format!("{method} {tpl} → {status}");
        let responses = &op["responses"];
        let resp = match &responses[status.to_string()] {
            Value::Null if status >= 400 && !responses["default"].is_null() => &responses["default"],
            Value::Null => return Err(format!("{at}: mã trạng thái chưa khai trong đặc tả")),
            r => r,
        };
        let resp = self.resolve(resp).map_err(|e| format!("{at}: {e}"))?;
        let Some(content) = resp["content"].as_object() else {
            return if body.is_null() {
                Ok(())
            } else {
                Err(format!("{at}: đặc tả không khai thân nhưng phản hồi có thân"))
            };
        };
        let media = content_type
            .and_then(|c| c.split(';').next())
            .map(|c| c.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let schema = content.get(&media).ok_or_else(|| {
            let declared: Vec<&String> = content.keys().collect();
            format!("{at}: Content-Type `{media}` không khớp đặc tả {declared:?}")
        })?;
        if !media.ends_with("json") {
            // Tệp (ví dụ `.xlsx`): đặc tả phải khai chuỗi nhị phân; nội dung tệp
            // do kiểm thử của route đọc lại, không kiểm theo lược đồ JSON.
            let s = self.resolve(&schema["schema"]).map_err(|e| format!("{at}: {e}"))?;
            return if s["type"] == "string" && s["format"] == "binary" {
                Ok(())
            } else {
                Err(format!(
                    "{at}: `{media}` không phải JSON, đặc tả phải khai string/binary"
                ))
            };
        }
        self.check(&schema["schema"], body, "$", Mode::Closed)
            .map_err(|e| format!("{at}: {e}"))
    }

    /// Request mà máy chủ đã nhận (phản hồi 2xx) phải đúng đặc tả: tham số truy
    /// vấn trong `path` (`?a=1&b=2`) và thân.
    pub fn check_request(&self, method: &str, path: &str, body: &Value) -> Result<(), String> {
        let (tpl, op) = self.operation(method, path)?;
        let at = format!("{method} {tpl} (request)");
        self.check_query(op, path).map_err(|e| format!("{at}: {e}"))?;
        let schema = &op["requestBody"]["content"]["application/json"]["schema"];
        match (schema, body) {
            (Value::Null, Value::Null) => Ok(()),
            (Value::Null, _) => Err(format!("{at}: đặc tả không khai thân request")),
            (s, b) => self.check(s, b, "$", Mode::Closed).map_err(|e| format!("{at}: {e}")),
        }
    }

    fn check_query(&self, op: &Value, path: &str) -> Result<(), String> {
        let mut declared = Map::new();
        for p in op["parameters"].as_array().into_iter().flatten() {
            let p = self.resolve(p)?;
            if p["in"] == "query" {
                if let Some(name) = p["name"].as_str() {
                    declared.insert(name.to_string(), p.clone());
                }
            }
        }
        let query = path.split_once('?').map(|(_, q)| q).unwrap_or("");
        let mut seen = BTreeSet::new();
        for pair in query.split('&').filter(|p| !p.is_empty()) {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            let p = declared
                .get(k)
                .ok_or_else(|| format!("tham số truy vấn `{k}` chưa khai trong đặc tả"))?;
            let schema = &p["schema"];
            let value = match self.resolve(schema)?["type"].as_str() {
                Some("integer") => v
                    .parse::<i64>()
                    .map(Value::from)
                    .map_err(|_| format!("tham số `{k}`: `{v}` không phải số nguyên"))?,
                Some("boolean") => Value::Bool(v == "true"),
                _ => Value::String(v.to_string()),
            };
            self.check(schema, &value, &format!("?{k}"), Mode::Closed)?;
            seen.insert(k.to_string());
        }
        for (name, p) in &declared {
            if p["required"] == true && !seen.contains(name) {
                return Err(format!("thiếu tham số truy vấn bắt buộc `{name}`"));
            }
        }
        Ok(())
    }

    /// Thao tác khớp `method path`, theo thứ tự ưu tiên của bộ định tuyến:
    /// đoạn cố định thắng tham số ở vị trí đầu tiên hai mẫu khác nhau
    /// (`/auth/policies/current` trước `/auth/policies/{version_id}`).
    fn operation(&self, method: &str, path: &str) -> Result<(String, &Value), String> {
        let path = path.split('?').next().unwrap_or(path);
        let segs: Vec<&str> = path.trim_matches('/').split('/').collect();
        let paths = self.spec["paths"].as_object().ok_or("đặc tả không có `paths`")?;
        let mut best: Option<(Vec<bool>, &String, &Value)> = None;
        for (tpl, item) in paths {
            let t: Vec<&str> = tpl.trim_matches('/').split('/').collect();
            if t.len() != segs.len() {
                continue;
            }
            let literal: Vec<bool> = t.iter().map(|a| !(a.starts_with('{') && a.ends_with('}'))).collect();
            let fits = t.iter().zip(&segs).zip(&literal).all(|((a, b), lit)| !lit || a == b);
            if fits && best.as_ref().is_none_or(|(l, ..)| literal > *l) {
                best = Some((literal, tpl, item));
            }
        }
        let (_, tpl, item) = best.ok_or_else(|| format!("{method} {path}: route chưa có trong đặc tả"))?;
        let op = &item[method.to_ascii_lowercase()];
        if op.is_null() {
            return Err(format!("{method} {tpl}: phương thức chưa có trong đặc tả"));
        }
        Ok((tpl.clone(), op))
    }

    fn resolve<'a>(&'a self, mut s: &'a Value) -> Result<&'a Value, String> {
        for _ in 0..16 {
            match s.get("$ref").and_then(Value::as_str) {
                None => return Ok(s),
                Some(r) => {
                    s = r
                        .strip_prefix('#')
                        .and_then(|p| self.spec.pointer(p))
                        .ok_or_else(|| format!("không tìm thấy `{r}`"))?;
                }
            }
        }
        Err("chuỗi `$ref` quá dài".into())
    }

    /// Tên trường khai ở tầng này, gộp qua `allOf`. `None` khi không biết đủ:
    /// tầng này có `oneOf`/`anyOf` (nhánh nào kiểm nhánh đó), hoặc lược đồ không
    /// nói gì về hình dạng (ví dụ một giá trị JSON bất kỳ).
    fn declared_props(&self, s: &Value) -> Result<Option<BTreeSet<String>>, String> {
        fn walk(c: &Contract, s: &Value, out: &mut BTreeSet<String>) -> Result<bool, String> {
            let s = c.resolve(s)?;
            if s.get("oneOf").is_some() || s.get("anyOf").is_some() {
                return Ok(false);
            }
            let mut known = s["type"] == "object";
            if let Some(p) = s["properties"].as_object() {
                out.extend(p.keys().cloned());
                known = true;
            }
            for sub in s["allOf"].as_array().into_iter().flatten() {
                if !walk(c, sub, out)? {
                    return Ok(false);
                }
                known = true;
            }
            Ok(known)
        }
        let mut out = BTreeSet::new();
        Ok(walk(self, s, &mut out)?.then_some(out))
    }

    fn check(&self, schema: &Value, v: &Value, at: &str, mode: Mode) -> Result<(), String> {
        let s = self.resolve(schema)?;
        for sub in s["allOf"].as_array().into_iter().flatten() {
            self.check(sub, v, at, Mode::Branch)?;
        }
        if let Some(branches) = s["oneOf"].as_array().or(s["anyOf"].as_array()) {
            let errs: Vec<String> = branches
                .iter()
                .filter_map(|b| self.check(b, v, at, mode).err())
                .collect();
            if errs.len() == branches.len() {
                return Err(format!("{at}: không khớp nhánh nào ({})", errs.join(" | ")));
            }
        }
        if let Some(e) = s["enum"].as_array() {
            if !e.contains(v) {
                return Err(format!("{at}: giá trị {v} ngoài tập {}", Value::Array(e.clone())));
            }
        }
        let types: Vec<&str> = match &s["type"] {
            Value::String(t) => vec![t.as_str()],
            Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        };
        if !types.is_empty() && !types.iter().any(|t| type_fits(t, v)) {
            return Err(format!("{at}: cần kiểu {types:?}, nhận {}", kind(v)));
        }
        match v {
            Value::Object(o) => self.check_object(s, o, at, mode)?,
            Value::Array(a) => {
                if let Some(items) = s.get("items") {
                    for (i, x) in a.iter().enumerate() {
                        self.check(items, x, &format!("{at}[{i}]"), Mode::Closed)?;
                    }
                }
            }
            Value::String(x) => {
                let n = x.chars().count() as f64;
                if s["minLength"].as_f64().is_some_and(|m| n < m) || s["maxLength"].as_f64().is_some_and(|m| n > m) {
                    return Err(format!("{at}: độ dài {n} ngoài giới hạn của đặc tả"));
                }
                match s["format"].as_str() {
                    Some("uuid") if !is_uuid(x) => return Err(format!("{at}: `{x}` không phải uuid")),
                    Some("date-time") if chrono::DateTime::parse_from_rfc3339(x).is_err() => {
                        return Err(format!("{at}: `{x}` không phải date-time RFC 3339"))
                    }
                    _ => {}
                }
            }
            Value::Number(n) => {
                let x = n.as_f64().unwrap_or(f64::NAN);
                if s["minimum"].as_f64().is_some_and(|m| x < m) || s["maximum"].as_f64().is_some_and(|m| x > m) {
                    return Err(format!("{at}: {n} ngoài khoảng của đặc tả"));
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn check_object(&self, s: &Value, o: &Map<String, Value>, at: &str, mode: Mode) -> Result<(), String> {
        for r in s["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if !o.contains_key(r) {
                return Err(format!("{at}: thiếu trường bắt buộc `{r}`"));
            }
        }
        let props = s["properties"].as_object();
        for (k, x) in o {
            if let Some(sub) = props.and_then(|p| p.get(k)) {
                self.check(sub, x, &format!("{at}.{k}"), Mode::Closed)?;
            }
        }
        let closed = match s.get("additionalProperties") {
            // `false` của một nhánh `allOf` không tính: trường của nhánh khác
            // (ví dụ nhãn của enum) là trường lạ với riêng nhánh đó.
            Some(Value::Bool(b)) => !b && mode == Mode::Closed,
            Some(sub) => {
                for (k, x) in o.iter().filter(|(k, _)| props.is_none_or(|p| !p.contains_key(*k))) {
                    self.check(sub, x, &format!("{at}.{k}"), Mode::Closed)?;
                }
                false
            }
            None => mode == Mode::Closed,
        };
        if closed {
            if let Some(known) = self.declared_props(s)? {
                if let Some(k) = o.keys().find(|k| !known.contains(*k)) {
                    return Err(format!("{at}: trường `{k}` không có trong đặc tả"));
                }
            }
        }
        Ok(())
    }
}

fn type_fits(t: &str, v: &Value) -> bool {
    match t {
        "null" => v.is_null(),
        "boolean" => v.is_boolean(),
        "string" => v.is_string(),
        "integer" => v.is_i64() || v.is_u64(),
        "number" => v.is_number(),
        "array" => v.is_array(),
        "object" => v.is_object(),
        _ => false,
    }
}

fn kind(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.char_indices().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use crate::openapi::{finish, Envelope, Paged};
    use serde_json::json;
    use utoipa::{IntoParams, OpenApi, ToSchema};

    #[derive(ToSchema)]
    struct Thing {
        #[schema(value_type = String, format = Uuid)]
        id: String,
        #[schema(max_length = 10)]
        name: String,
        note: Option<String>,
    }

    #[derive(ToSchema)]
    #[serde(tag = "status", rename_all = "snake_case")]
    enum Outcome {
        Ok(Box<Thing>),
        Pending { retry_in: u32 },
    }

    #[derive(ToSchema)]
    #[serde(deny_unknown_fields)]
    struct NewThing {
        name: String,
    }

    #[derive(ToSchema)]
    #[serde(deny_unknown_fields)]
    struct Upload {
        file: String,
    }

    /// Thân có nhãn, nhánh mang `deny_unknown_fields` (mẫu mọi request của repo).
    #[derive(ToSchema)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    enum NewSource {
        Upload(Box<Upload>),
        Link { url: String },
    }

    #[derive(ToSchema)]
    struct Empty {}

    /// Tệp tải về.
    #[derive(ToSchema)]
    #[schema(value_type = String, format = Binary)]
    struct File(Vec<u8>);

    #[derive(IntoParams)]
    #[into_params(parameter_in = Query)]
    struct Find {
        #[param(minimum = 1, maximum = 500)]
        limit: Option<u32>,
        q: String,
    }

    #[utoipa::path(post, path = "/things", request_body = NewThing, responses(
        (status = 201, description = "", body = Envelope<Thing>),
        (status = 202, description = "", body = Envelope<Outcome>)))]
    async fn create() {}

    #[utoipa::path(get, path = "/things/{id}", params(("id" = String, Path)), responses(
        (status = 200, description = "", body = Envelope<Thing>),
        (status = 204, description = "")))]
    async fn get_one() {}

    #[utoipa::path(get, path = "/things/latest", params(Find), responses(
        (status = 200, description = "", body = Paged<Thing>)))]
    async fn latest() {}

    #[utoipa::path(post, path = "/sources", request_body = NewSource, responses(
        (status = 200, description = "", body = Envelope<Empty>)))]
    async fn source() {}

    #[utoipa::path(get, path = "/a/{x}/c/d", params(("x" = String, Path)), responses((status = 200, description = "")))]
    async fn route_one() {}

    #[utoipa::path(post, path = "/a/b/{y}/{z}", params(("y" = String, Path), ("z" = String, Path)),
        responses((status = 200, description = "")))]
    async fn route_two() {}

    #[utoipa::path(get, path = "/files/{x}", params(("x" = String, Path)), responses(
        (status = 200, description = "", content_type = "application/pdf", body = File)))]
    async fn file() {}

    #[utoipa::path(get, path = "/texts/{x}", params(("x" = String, Path)), responses(
        (status = 200, description = "", content_type = "text/csv", body = Thing)))]
    async fn text() {}

    #[derive(OpenApi)]
    #[openapi(paths(create, get_one, latest, source, route_one, route_two, file, text))]
    struct Api;

    fn contract() -> Contract {
        let mut api = Api::openapi();
        finish(&mut api);
        Contract::new(&api).unwrap_or_else(|e| panic!("{e}"))
    }

    const ID: &str = "0190f1e2-3c4d-7e5f-8a9b-0c1d2e3f4a5b";
    const JSON: Option<&str> = Some("application/json");
    const PROBLEM: Option<&str> = Some("application/problem+json");

    fn meta() -> Value {
        json!({ "request_id": "r", "trace_id": "t", "server_time": "2026-11-23T10:00:00Z" })
    }

    fn err_has(r: Result<(), String>, needle: &str) -> bool {
        r.is_err_and(|e| e.contains(needle))
    }

    #[test]
    fn a_file_response_must_be_declared_binary() {
        let c = contract();
        let pdf = Some("application/pdf");
        assert_eq!(c.check_response("GET", "/files/x", 200, pdf, &Value::Null), Ok(()));
        assert!(err_has(
            c.check_response("GET", "/files/x", 200, JSON, &Value::Null),
            "Content-Type"
        ));
        assert!(
            err_has(
                c.check_response("GET", "/texts/x", 200, Some("text/csv"), &Value::Null),
                "string/binary"
            ),
            "phản hồi không phải JSON mà đặc tả khai một đối tượng"
        );
    }

    #[test]
    fn a_conforming_response_passes_and_each_kind_of_drift_is_caught() {
        let c = contract();
        let ok = json!({ "data": { "id": ID, "name": "A", "note": null }, "meta": meta() });
        assert_eq!(c.check_response("POST", "/things", 201, JSON, &ok), Ok(()));
        assert!(
            err_has(
                c.check_response("POST", "/things", 201, Some("text/plain"), &ok),
                "Content-Type"
            ),
            "Content-Type phải đúng đặc tả"
        );
        assert!(c.check_response("POST", "/things", 201, None, &ok).is_err());

        let mut extra = ok.clone();
        extra["data"]["secret"] = json!("lộ");
        assert!(
            err_has(c.check_response("POST", "/things", 201, JSON, &extra), "`secret`"),
            "trường thừa"
        );
        let missing = json!({ "data": { "id": ID, "note": null }, "meta": meta() });
        assert!(err_has(
            c.check_response("POST", "/things", 201, JSON, &missing),
            "`name`"
        ));
        let wrong = json!({ "data": { "id": "không-phải-uuid", "name": "A" }, "meta": meta() });
        assert!(err_has(c.check_response("POST", "/things", 201, JSON, &wrong), "uuid"));
        let long = json!({ "data": { "id": ID, "name": "quá-mười-ký-tự" }, "meta": meta() });
        assert!(err_has(c.check_response("POST", "/things", 201, JSON, &long), "độ dài"));
        let bad_time = json!({ "data": { "id": ID, "name": "A" }, "meta": { "request_id": "r", "trace_id": "t", "server_time": "hôm qua" } });
        assert!(err_has(
            c.check_response("POST", "/things", 201, JSON, &bad_time),
            "date-time"
        ));
        assert!(
            err_has(c.check_response("POST", "/things", 200, JSON, &ok), "chưa khai"),
            "mã chưa khai"
        );
        assert!(c.check_response("DELETE", "/things", 204, None, &Value::Null).is_err());
        assert!(c.check_response("GET", "/khong-co", 200, JSON, &ok).is_err());
    }

    #[test]
    fn tagged_enums_empty_objects_pages_errors_and_bodiless_responses() {
        let c = contract();
        let pending = json!({ "data": { "status": "pending", "retry_in": 3 }, "meta": meta() });
        assert_eq!(c.check_response("POST", "/things", 202, JSON, &pending), Ok(()));
        let flat = json!({ "data": { "status": "ok", "id": ID, "name": "A" }, "meta": meta() });
        assert_eq!(c.check_response("POST", "/things", 202, JSON, &flat), Ok(()));
        let bad = json!({ "data": { "status": "ok", "id": ID, "name": "A", "x": 1 }, "meta": meta() });
        assert!(
            c.check_response("POST", "/things", 202, JSON, &bad).is_err(),
            "trường thừa trong nhánh allOf"
        );
        let neg = json!({ "data": { "status": "pending", "retry_in": -1 }, "meta": meta() });
        assert!(
            c.check_response("POST", "/things", 202, JSON, &neg).is_err(),
            "số âm cho u32"
        );
        let unknown = json!({ "data": { "status": "khác" }, "meta": meta() });
        assert!(
            c.check_response("POST", "/things", 202, JSON, &unknown).is_err(),
            "nhãn ngoài tập"
        );

        let empty = json!({ "data": {}, "meta": meta() });
        assert_eq!(c.check_response("POST", "/sources", 200, JSON, &empty), Ok(()));
        let leak = json!({ "data": { "secret": "x" }, "meta": meta() });
        assert!(
            c.check_response("POST", "/sources", 200, JSON, &leak).is_err(),
            "object rỗng là đóng"
        );

        let mut page_meta = meta();
        page_meta["next_cursor"] = Value::Null;
        page_meta["limit"] = json!(50);
        let page = json!({ "data": [{ "id": ID, "name": "A" }], "meta": page_meta });
        assert_eq!(
            c.check_response("GET", "/things/latest?q=x", 200, JSON, &page),
            Ok(()),
            "đoạn cố định thắng tham số"
        );
        let bad_item = json!({ "data": [{ "id": ID }], "meta": page["meta"].clone() });
        assert!(err_has(
            c.check_response("GET", "/things/latest", 200, JSON, &bad_item),
            "$.data[0]"
        ));
        assert_eq!(
            c.check_response("GET", &format!("/things/{ID}"), 204, None, &Value::Null),
            Ok(())
        );
        assert!(c
            .check_response("GET", &format!("/things/{ID}"), 204, None, &json!({}))
            .is_err());

        let problem = json!({ "type": "about:blank", "title": "Not Found", "status": 404, "code": "THING.NOT_FOUND",
            "detail": "…", "instance": "/things/x", "error_id": "e", "trace_id": "t", "retryable": false });
        assert_eq!(c.check_response("GET", "/things/x", 404, PROBLEM, &problem), Ok(()));
        assert!(
            c.check_response("GET", "/things/x", 404, JSON, &problem).is_err(),
            "lỗi phải là problem+json"
        );
        assert!(c
            .check_response("GET", "/things/x", 404, PROBLEM, &json!({ "message": "lỗi" }))
            .is_err());
    }

    #[test]
    fn route_choice_follows_router_priority() {
        let c = contract();
        // `/a/b/c/d`: đoạn thứ hai `b` cố định ở mẫu sau, tham số ở mẫu trước.
        assert!(err_has(
            c.check_response("GET", "/a/b/c/d", 200, None, &Value::Null),
            "/a/b/{y}/{z}"
        ));
        assert_eq!(c.check_response("GET", "/a/x/c/d", 200, None, &Value::Null), Ok(()));
    }

    #[test]
    fn request_bodies_and_query_parameters_are_checked() {
        let c = contract();
        assert_eq!(c.check_request("POST", "/things", &json!({ "name": "A" })), Ok(()));
        assert!(c
            .check_request("POST", "/things", &json!({ "name": "A", "x": 1 }))
            .is_err());
        assert!(c
            .check_request("GET", "/things/latest?q=a", &json!({ "name": "A" }))
            .is_err());

        assert_eq!(
            c.check_request("GET", "/things/latest?q=a&limit=50", &Value::Null),
            Ok(())
        );
        assert!(
            err_has(
                c.check_request("GET", "/things/latest?q=a&foo=1", &Value::Null),
                "`foo`"
            ),
            "tham số lạ"
        );
        assert!(
            err_has(c.check_request("GET", "/things/latest", &Value::Null), "`q`"),
            "thiếu tham số bắt buộc"
        );
        assert!(
            c.check_request("GET", "/things/latest?q=a&limit=0", &Value::Null)
                .is_err(),
            "ngoài khoảng"
        );
        assert!(
            c.check_request("GET", "/things/latest?q=a&limit=năm", &Value::Null)
                .is_err(),
            "không phải số"
        );

        // Enum có nhãn, nhánh mang deny_unknown_fields: nhãn không phải trường lạ.
        assert_eq!(
            c.check_request("POST", "/sources", &json!({ "kind": "upload", "file": "a.csv" })),
            Ok(())
        );
        assert_eq!(
            c.check_request("POST", "/sources", &json!({ "kind": "link", "url": "https://x" })),
            Ok(())
        );
        assert!(c
            .check_request("POST", "/sources", &json!({ "kind": "upload", "file": "a", "x": 1 }))
            .is_err());
    }
}
