//! Phong bì phản hồi và phân trang theo con trỏ (CLAUDE.md mục 6).
//!
//! Phản hồi thành công của mọi route nghiệp vụ có cùng một hình dạng:
//!
//! ```json
//! { "data": …, "meta": { "request_id": "…", "trace_id": "…", "server_time": "…" } }
//! ```
//!
//! Danh sách thêm `meta.next_cursor` (null khi hết) và `meta.limit`. Handler trả
//! [`Data`] (dựng bằng [`data`], [`created`] hoặc [`Page::into_data`]); lớp
//! cửa vào điền `meta` khi đã biết mã request, nên handler không phải nhớ.
//!
//! `/health`, `/ready` không dùng phong bì: chúng dành cho bộ điều phối.

use axum::body::Body;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use kaori_core::Problem;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Số dòng mặc định và tối đa của một trang.
pub const DEFAULT_LIMIT: u32 = 50;
pub const MAX_LIMIT: u32 = 500;

/// Phần thân thành công, chờ lớp cửa vào bọc thành phong bì.
#[derive(Debug, Clone, PartialEq)]
pub struct EnvelopeBody {
    pub data: Value,
    /// Trường thêm vào `meta` (ví dụ `next_cursor`).
    pub meta: Map<String, Value>,
}

/// Phản hồi của một route nghiệp vụ. Dựng bằng [`data`], [`created`] hoặc [`Page::into_data`].
#[derive(Debug)]
pub struct Data {
    status: StatusCode,
    body: Result<EnvelopeBody, Problem>,
    replay: bool,
}

/// Đánh dấu phản hồi chứa bí mật (token lời mời…): lớp chống gửi trùng không
/// lưu thân để trả lại khi gửi lại.
#[derive(Debug, Clone, Copy)]
pub struct NoReplay;

impl Data {
    /// Phản hồi chứa bí mật; không được lưu để trả lại (xem [`NoReplay`]).
    pub fn no_replay(mut self) -> Self {
        self.replay = false;
        self
    }

    /// Dựng lại từ phần thân đã lưu (lớp chống gửi trùng dùng khi trả lại).
    pub fn from_stored(status: StatusCode, body: EnvelopeBody) -> Self {
        Data {
            status,
            body: Ok(body),
            replay: true,
        }
    }
}

fn to_value<T: Serialize>(v: T) -> Result<Value, Problem> {
    serde_json::to_value(v).map_err(Problem::internal)
}

/// 200 kèm `data`.
pub fn data<T: Serialize>(v: T) -> Data {
    Data {
        status: StatusCode::OK,
        body: to_value(v).map(|data| EnvelopeBody { data, meta: Map::new() }),
        replay: true,
    }
}

/// 201 kèm `data`.
pub fn created<T: Serialize>(v: T) -> Data {
    Data {
        status: StatusCode::CREATED,
        ..data(v)
    }
}

impl IntoResponse for Data {
    /// Chưa dựng thân ở đây: gắn phần thân vào phản hồi để lớp cửa vào bọc kèm
    /// `meta`, như cách lỗi được dựng.
    fn into_response(self) -> Response {
        match self.body {
            Err(p) => crate::ApiError(p).into_response(),
            Ok(body) => {
                let mut resp = Response::new(Body::empty());
                *resp.status_mut() = self.status;
                resp.extensions_mut().insert(body);
                if !self.replay {
                    resp.extensions_mut().insert(NoReplay);
                }
                resp
            }
        }
    }
}

/// Tham số phân trang `?cursor=&limit=`.
#[derive(Debug, Clone, Default, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// `meta.next_cursor` của trang trước; bỏ trống để lấy trang đầu.
    #[serde(default)]
    pub cursor: Option<String>,
    /// Số dòng một trang, mặc định 50. Giá trị ngoài 1–500 được kẹp về giới hạn gần nhất.
    #[serde(default)]
    pub limit: Option<u32>,
}

impl PageQuery {
    /// Số dòng của trang: mặc định 50, kẹp trong 1–500.
    pub fn limit(&self) -> u32 {
        self.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
    }

    /// Số dòng cần đọc: một dòng thừa để biết còn trang sau không.
    pub fn fetch(&self) -> i64 {
        i64::from(self.limit()) + 1
    }

    /// Khoá của dòng cuối trang trước. Con trỏ hỏng thì lỗi `validation`.
    pub fn after<K: DeserializeOwned>(&self) -> Result<Option<K>, Problem> {
        let Some(c) = self.cursor.as_deref().filter(|c| !c.is_empty()) else {
            return Ok(None);
        };
        let bad = || {
            Problem::validation(
                "PAGE.CURSOR_INVALID",
                "Con trỏ phân trang không hợp lệ. Hãy tải lại từ đầu.",
            )
        };
        let raw = URL_SAFE_NO_PAD.decode(c).map_err(|_| bad())?;
        serde_json::from_slice(&raw).map(Some).map_err(|_| bad())
    }
}

/// Một trang kết quả. Đọc `query.fetch()` dòng theo thứ tự khoá, rồi gọi [`Page::new`].
pub struct Page<T> {
    items: Vec<T>,
    next_cursor: Option<String>,
    limit: u32,
}

impl<T: Serialize> Page<T> {
    /// `rows` là kết quả đọc `query.fetch()` dòng; `key` lấy khoá phân trang của một dòng.
    pub fn new<K: Serialize>(mut rows: Vec<T>, query: &PageQuery, key: impl Fn(&T) -> K) -> Result<Self, Problem> {
        let limit = query.limit();
        let more = rows.len() > limit as usize;
        rows.truncate(limit as usize);
        let next_cursor = match (more, rows.last()) {
            (true, Some(last)) => {
                Some(URL_SAFE_NO_PAD.encode(serde_json::to_vec(&key(last)).map_err(Problem::internal)?))
            }
            _ => None,
        };
        Ok(Page {
            items: rows,
            next_cursor,
            limit,
        })
    }

    pub fn into_data(self) -> Data {
        let mut d = data(self.items);
        if let Ok(body) = &mut d.body {
            body.meta.insert(
                "next_cursor".into(),
                self.next_cursor.map_or(Value::Null, Value::String),
            );
            body.meta.insert("limit".into(), Value::from(self.limit));
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_defaults_and_is_clamped() {
        assert_eq!(PageQuery::default().limit(), 50);
        let q = |l| PageQuery {
            cursor: None,
            limit: Some(l),
        };
        assert_eq!(q(0).limit(), 1);
        assert_eq!(q(10_000).limit(), 500);
        assert_eq!(q(20).fetch(), 21);
    }

    #[test]
    fn a_page_reports_a_cursor_only_when_more_rows_exist_and_the_cursor_round_trips() {
        let q = PageQuery {
            cursor: None,
            limit: Some(2),
        };
        let p = Page::new(vec![1, 2, 3], &q, |n| (*n, "k".to_string())).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(p.items, vec![1, 2]);
        let next = PageQuery {
            cursor: p.next_cursor.clone(),
            limit: Some(2),
        };
        assert_eq!(next.after::<(i32, String)>().ok().flatten(), Some((2, "k".to_string())));
        let last = Page::new(vec![1, 2], &q, |n| *n).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(last.next_cursor.is_none());
    }

    #[test]
    fn a_tampered_cursor_is_a_validation_error() {
        let q = PageQuery {
            cursor: Some("không-phải-con-trỏ".into()),
            limit: None,
        };
        assert_eq!(
            q.after::<(i32, String)>().err().map(|p| p.code.clone()).as_deref(),
            Some("PAGE.CURSOR_INVALID")
        );
    }
}
