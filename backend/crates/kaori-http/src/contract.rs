//! Kiểm hợp đồng: so request và phản hồi thật với đặc tả OpenAPI.
//!
//! Dùng trong kiểm thử. Bộ trợ giúp gọi API của kiểm thử chuyển mọi cặp
//! request/phản hồi qua đây, nên đặc tả lệch mã (thiếu trường, thừa trường,
//! sai kiểu, mã trạng thái chưa khai) làm kiểm thử đỏ, thay vì lọt sang kiểu
//! TypeScript của giao diện.
//!
//! Kiểm một tập con của JSON Schema đủ cho đặc tả utoipa sinh ra: `$ref`,
//! `type` (kể cả `["string", "null"]`), `properties`, `required`,
//! `additionalProperties`, `items`, `enum`, `allOf`, `oneOf`, `anyOf`,
//! `minimum`, định dạng `uuid` và `date-time`. Đối tượng có khai `properties`
//! thì không được có trường lạ: trường thừa trong phản hồi là trường giao
//! diện không biết tới.

use std::collections::BTreeSet;

use serde_json::Value;

/// Đặc tả đã nạp, sẵn để kiểm.
pub struct Contract {
    spec: Value,
}

impl Contract {
    pub fn new(api: &utoipa::openapi::OpenApi) -> Self {
        Contract {
            spec: serde_json::to_value(api).unwrap_or_default(),
        }
    }

    /// Phản hồi `status` với thân `body` (null khi không có thân) của `method path`.
    pub fn check_response(&self, method: &str, path: &str, status: u16, body: &Value) -> Result<(), String> {
        let (tpl, op) = self.operation(method, path)?;
        let at = format!("{method} {tpl} → {status}");
        let responses = &op["responses"];
        let resp = match &responses[status.to_string()] {
            Value::Null if status >= 400 => &responses["default"],
            Value::Null => return Err(format!("{at}: mã trạng thái chưa khai trong đặc tả")),
            r => r,
        };
        let resp = self.resolve(resp).map_err(|e| format!("{at}: {e}"))?;
        match resp["content"].as_object().and_then(|c| c.values().next()) {
            None if body.is_null() => Ok(()),
            None => Err(format!("{at}: đặc tả không khai thân nhưng phản hồi có thân")),
            Some(media) => self
                .check(&media["schema"], body, "$", true)
                .map_err(|e| format!("{at}: {e}")),
        }
    }

    /// Thân request mà máy chủ đã nhận (phản hồi 2xx) phải đúng đặc tả.
    pub fn check_request(&self, method: &str, path: &str, body: &Value) -> Result<(), String> {
        let (tpl, op) = self.operation(method, path)?;
        let at = format!("{method} {tpl} (thân request)");
        let schema = &op["requestBody"]["content"]["application/json"]["schema"];
        match (schema, body) {
            (Value::Null, Value::Null) => Ok(()),
            (Value::Null, _) => Err(format!("{at}: đặc tả không khai thân request")),
            (s, b) => self.check(s, b, "$", true).map_err(|e| format!("{at}: {e}")),
        }
    }

    /// Thao tác khớp `method path`. Mẫu có nhiều đoạn cố định hơn được ưu tiên
    /// (`/auth/policies/current` trước `/auth/policies/{version_id}`).
    fn operation(&self, method: &str, path: &str) -> Result<(String, &Value), String> {
        let path = path.split('?').next().unwrap_or(path);
        let segs: Vec<&str> = path.trim_matches('/').split('/').collect();
        let paths = self.spec["paths"].as_object().ok_or("đặc tả không có `paths`")?;
        let mut best: Option<(usize, &String, &Value)> = None;
        for (tpl, item) in paths {
            let t: Vec<&str> = tpl.trim_matches('/').split('/').collect();
            if t.len() != segs.len() {
                continue;
            }
            let mut literal = 0;
            let fits = t.iter().zip(&segs).all(|(a, b)| {
                let param = a.starts_with('{') && a.ends_with('}');
                if !param && a == b {
                    literal += 1;
                }
                param || a == b
            });
            if fits && best.is_none_or(|(l, ..)| literal > l) {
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

    /// Tên trường khai ở tầng này, gộp qua `allOf`. `None` khi tầng này có
    /// `oneOf`/`anyOf` (không biết nhánh nào) hoặc không khai trường nào.
    fn declared_props(&self, s: &Value) -> Result<Option<BTreeSet<String>>, String> {
        fn walk(c: &Contract, s: &Value, out: &mut BTreeSet<String>) -> Result<bool, String> {
            let s = c.resolve(s)?;
            if s.get("oneOf").is_some() || s.get("anyOf").is_some() {
                return Ok(false);
            }
            if let Some(p) = s["properties"].as_object() {
                out.extend(p.keys().cloned());
            }
            for sub in s["allOf"].as_array().into_iter().flatten() {
                if !walk(c, sub, out)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        let mut out = BTreeSet::new();
        Ok((walk(self, s, &mut out)? && !out.is_empty()).then_some(out))
    }

    fn check(&self, schema: &Value, v: &Value, at: &str, strict: bool) -> Result<(), String> {
        let s = self.resolve(schema)?;
        for sub in s["allOf"].as_array().into_iter().flatten() {
            self.check(sub, v, at, false)?;
        }
        if let Some(branches) = s["oneOf"].as_array().or(s["anyOf"].as_array()) {
            let errs: Vec<String> = branches
                .iter()
                .filter_map(|b| self.check(b, v, at, strict).err())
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
            Value::Object(o) => self.check_object(s, o, at, strict)?,
            Value::Array(a) => {
                if let Some(items) = s.get("items") {
                    for (i, x) in a.iter().enumerate() {
                        self.check(items, x, &format!("{at}[{i}]"), true)?;
                    }
                }
            }
            Value::String(x) => match s["format"].as_str() {
                Some("uuid") if !is_uuid(x) => return Err(format!("{at}: `{x}` không phải uuid")),
                Some("date-time") if chrono::DateTime::parse_from_rfc3339(x).is_err() => {
                    return Err(format!("{at}: `{x}` không phải date-time RFC 3339"))
                }
                _ => {}
            },
            Value::Number(n) => {
                if let (Some(min), Some(x)) = (s["minimum"].as_f64(), n.as_f64()) {
                    if x < min {
                        return Err(format!("{at}: {n} nhỏ hơn {min}"));
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn check_object(
        &self,
        s: &Value,
        o: &serde_json::Map<String, Value>,
        at: &str,
        strict: bool,
    ) -> Result<(), String> {
        for r in s["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if !o.contains_key(r) {
                return Err(format!("{at}: thiếu trường bắt buộc `{r}`"));
            }
        }
        let props = s["properties"].as_object();
        for (k, x) in o {
            if let Some(sub) = props.and_then(|p| p.get(k)) {
                self.check(sub, x, &format!("{at}.{k}"), true)?;
            }
        }
        let closed = match s.get("additionalProperties") {
            Some(Value::Bool(b)) => !b,
            Some(sub) => {
                for (k, x) in o.iter().filter(|(k, _)| props.is_none_or(|p| !p.contains_key(*k))) {
                    self.check(sub, x, &format!("{at}.{k}"), true)?;
                }
                false
            }
            None => strict,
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
    use utoipa::{OpenApi, ToSchema};

    /// Đứng thay `uuid::Uuid` (crate này không phụ thuộc uuid).
    #[derive(ToSchema)]
    #[schema(value_type = String, format = Uuid)]
    struct Id(String);

    #[derive(ToSchema)]
    struct Thing {
        #[schema(value_type = String, format = Uuid)]
        id: String,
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

    #[utoipa::path(post, path = "/things", request_body = NewThing, responses(
        (status = 201, description = "", body = Envelope<Thing>),
        (status = 202, description = "", body = Envelope<Outcome>)))]
    async fn create() {}

    #[utoipa::path(get, path = "/things/{id}", params(("id" = String, Path)), responses(
        (status = 200, description = "", body = Envelope<Thing>),
        (status = 204, description = "")))]
    async fn get_one() {}

    #[utoipa::path(get, path = "/things/latest", responses((status = 200, description = "", body = Paged<Thing>)))]
    async fn latest() {}

    #[derive(OpenApi)]
    #[openapi(paths(create, get_one, latest))]
    struct Api;

    fn contract() -> Contract {
        let mut api = Api::openapi();
        finish(&mut api);
        Contract::new(&api)
    }

    const ID: &str = "0190f1e2-3c4d-7e5f-8a9b-0c1d2e3f4a5b";

    fn meta() -> Value {
        json!({ "request_id": "r", "trace_id": "t", "server_time": "2026-11-23T10:00:00Z" })
    }

    fn err_has(r: Result<(), String>, needle: &str) -> bool {
        r.is_err_and(|e| e.contains(needle))
    }

    #[test]
    fn a_conforming_response_passes_and_each_kind_of_drift_is_caught() {
        let c = contract();
        let ok = json!({ "data": { "id": ID, "name": "A", "note": null }, "meta": meta() });
        assert_eq!(c.check_response("POST", "/things", 201, &ok), Ok(()));

        let mut extra = ok.clone();
        extra["data"]["secret"] = json!("lộ");
        assert!(
            err_has(c.check_response("POST", "/things", 201, &extra), "`secret`"),
            "trường thừa"
        );
        let missing = json!({ "data": { "id": ID, "note": null }, "meta": meta() });
        assert!(
            err_has(c.check_response("POST", "/things", 201, &missing), "`name`"),
            "thiếu trường"
        );
        let wrong = json!({ "data": { "id": "không-phải-uuid", "name": "A" }, "meta": meta() });
        assert!(
            err_has(c.check_response("POST", "/things", 201, &wrong), "uuid"),
            "sai định dạng"
        );
        assert!(
            err_has(c.check_response("POST", "/things", 200, &ok), "chưa khai"),
            "mã chưa khai"
        );
        assert!(
            c.check_response("DELETE", "/things", 204, &Value::Null).is_err(),
            "phương thức chưa khai"
        );
        assert!(
            c.check_response("GET", "/khong-co", 200, &ok).is_err(),
            "route chưa khai"
        );
    }

    #[test]
    fn tagged_enums_pages_errors_and_bodiless_responses() {
        let c = contract();
        let pending = json!({ "data": { "status": "pending", "retry_in": 3 }, "meta": meta() });
        assert_eq!(c.check_response("POST", "/things", 202, &pending), Ok(()));
        let flat = json!({ "data": { "status": "ok", "id": ID, "name": "A" }, "meta": meta() });
        assert_eq!(c.check_response("POST", "/things", 202, &flat), Ok(()));
        let bad = json!({ "data": { "status": "ok", "id": ID, "name": "A", "x": 1 }, "meta": meta() });
        assert!(
            c.check_response("POST", "/things", 202, &bad).is_err(),
            "trường thừa trong nhánh allOf"
        );
        let neg = json!({ "data": { "status": "pending", "retry_in": -1 }, "meta": meta() });
        assert!(c.check_response("POST", "/things", 202, &neg).is_err(), "số âm cho u32");

        let mut page_meta = meta();
        page_meta["next_cursor"] = Value::Null;
        page_meta["limit"] = json!(50);
        let page = json!({ "data": [{ "id": ID, "name": "A" }], "meta": page_meta });
        assert_eq!(
            c.check_response("GET", "/things/latest?limit=50", 200, &page),
            Ok(()),
            "đoạn cố định thắng tham số"
        );
        assert_eq!(
            c.check_response("GET", &format!("/things/{ID}"), 204, &Value::Null),
            Ok(())
        );
        assert!(c
            .check_response("GET", &format!("/things/{ID}"), 204, &json!({}))
            .is_err());

        let problem = json!({ "type": "about:blank", "title": "Not Found", "status": 404, "code": "THING.NOT_FOUND",
            "detail": "…", "instance": "/things/x", "error_id": "e", "trace_id": "t", "retryable": false });
        assert_eq!(c.check_response("GET", "/things/x", 404, &problem), Ok(()));
        assert!(
            c.check_response("GET", "/things/x", 404, &json!({ "message": "lỗi" }))
                .is_err(),
            "lỗi phải là RFC 7807"
        );
    }

    #[test]
    fn request_bodies_are_checked_against_the_declared_schema() {
        let c = contract();
        assert_eq!(c.check_request("POST", "/things", &json!({ "name": "A" })), Ok(()));
        assert!(c
            .check_request("POST", "/things", &json!({ "name": "A", "x": 1 }))
            .is_err());
        assert!(c
            .check_request("GET", "/things/latest", &json!({ "name": "A" }))
            .is_err());
        assert_eq!(c.check_request("GET", "/things/latest", &Value::Null), Ok(()));
    }
}
