//! Cổng `ObjectStore`: kho tệp (tệp gốc của tầng Bronze, tài liệu, tệp xuất).
//!
//! Hợp đồng:
//!
//! - **Khoá luôn có tiền tố tenant** ([`ObjectKey`]). Không tạo được khoá thiếu
//!   tenant, nên không ghi nhầm tệp của tenant này vào chỗ của tenant khác, và
//!   tách một khách ra hạ tầng riêng là chép theo tiền tố.
//! - **Ghi chỉ-tạo-mới** cho tầng chỉ ghi thêm (K-2): ghi đè bị từ chối.
//!
//! Bộ nối hiện có: bộ nhớ (kiểm thử) và thư mục trên đĩa (máy lập trình, máy
//! chủ đơn). Bộ nối S3 cài cùng giao diện khi có AWS.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use async_trait::async_trait;
use kaori_core::Problem;

/// Khoá của một tệp: `tenant/<tenant_id>/<đường dẫn>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ObjectKey(String);

fn safe_segment(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

impl ObjectKey {
    /// `path` gồm các đoạn cách nhau bằng `/`; mỗi đoạn chỉ có chữ, số, `-`, `_`, `.`.
    /// Đoạn `..`, đường dẫn tuyệt đối và dấu `\` bị từ chối.
    pub fn new(tenant_id: &str, path: &str) -> Result<Self, Problem> {
        let bad = || Problem::validation("STORE.INVALID_KEY", "Khoá tệp không hợp lệ.");
        if !safe_segment(tenant_id) || path.is_empty() || !path.split('/').all(safe_segment) {
            return Err(bad());
        }
        Ok(ObjectKey(format!("tenant/{tenant_id}/{path}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutMode {
    /// Ghi đè nếu đã có.
    Overwrite,
    /// Chỉ tạo mới; đã có thì lỗi `conflict`. Dùng cho tầng chỉ ghi thêm (K-2).
    CreateOnly,
}

#[async_trait]
pub trait ObjectStore: Send + Sync {
    async fn put(&self, key: &ObjectKey, data: &[u8], mode: PutMode) -> Result<(), Problem>;
    /// Không có tệp thì lỗi `not_found`.
    async fn get(&self, key: &ObjectKey) -> Result<Vec<u8>, Problem>;
    async fn exists(&self, key: &ObjectKey) -> Result<bool, Problem>;
    /// Xoá tệp không tồn tại không phải là lỗi.
    async fn delete(&self, key: &ObjectKey) -> Result<(), Problem>;
}

fn already_exists() -> Problem {
    Problem::conflict("STORE.ALREADY_EXISTS", "Tệp đã tồn tại và không được ghi đè.")
}

fn missing() -> Problem {
    Problem::not_found("STORE.NOT_FOUND", "Không tìm thấy tệp.")
}

/// Kho tệp trong bộ nhớ, cho kiểm thử.
#[derive(Default)]
pub struct MemoryStore {
    files: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, f: impl FnOnce(&mut HashMap<String, Vec<u8>>) -> T) -> Result<T, Problem> {
        match self.files.lock() {
            Ok(mut m) => Ok(f(&mut m)),
            Err(_) => Err(Problem::internal_msg("kho tệp trong bộ nhớ bị hỏng khoá")),
        }
    }
}

#[async_trait]
impl ObjectStore for MemoryStore {
    async fn put(&self, key: &ObjectKey, data: &[u8], mode: PutMode) -> Result<(), Problem> {
        self.with(|m| {
            if mode == PutMode::CreateOnly && m.contains_key(key.as_str()) {
                return Err(already_exists());
            }
            m.insert(key.as_str().to_string(), data.to_vec());
            Ok(())
        })?
    }

    async fn get(&self, key: &ObjectKey) -> Result<Vec<u8>, Problem> {
        self.with(|m| m.get(key.as_str()).cloned())?.ok_or_else(missing)
    }

    async fn exists(&self, key: &ObjectKey) -> Result<bool, Problem> {
        self.with(|m| m.contains_key(key.as_str()))
    }

    async fn delete(&self, key: &ObjectKey) -> Result<(), Problem> {
        self.with(|m| {
            m.remove(key.as_str());
        })
    }
}

/// Kho tệp trên đĩa: mỗi khoá là một tệp dưới thư mục gốc.
pub struct FsStore {
    root: PathBuf,
}

impl FsStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        FsStore { root: root.into() }
    }

    fn path(&self, key: &ObjectKey) -> PathBuf {
        // ObjectKey đã chặn `..` và đường dẫn tuyệt đối, nên phép nối không thoát khỏi thư mục gốc.
        key.as_str().split('/').fold(self.root.clone(), |p, seg| p.join(seg))
    }
}

#[async_trait]
impl ObjectStore for FsStore {
    async fn put(&self, key: &ObjectKey, data: &[u8], mode: PutMode) -> Result<(), Problem> {
        let path = self.path(key);
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await.map_err(Problem::internal)?;
        }
        match mode {
            PutMode::Overwrite => tokio::fs::write(&path, data).await.map_err(Problem::internal),
            PutMode::CreateOnly => {
                use tokio::io::AsyncWriteExt;
                let opened = tokio::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                    .await;
                match opened {
                    Ok(mut f) => {
                        f.write_all(data).await.map_err(Problem::internal)?;
                        f.flush().await.map_err(Problem::internal)
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(already_exists()),
                    Err(e) => Err(Problem::internal(e)),
                }
            }
        }
    }

    async fn get(&self, key: &ObjectKey) -> Result<Vec<u8>, Problem> {
        match tokio::fs::read(self.path(key)).await {
            Ok(data) => Ok(data),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(missing()),
            Err(e) => Err(Problem::internal(e)),
        }
    }

    async fn exists(&self, key: &ObjectKey) -> Result<bool, Problem> {
        tokio::fs::try_exists(self.path(key)).await.map_err(Problem::internal)
    }

    async fn delete(&self, key: &ObjectKey) -> Result<(), Problem> {
        match tokio::fs::remove_file(self.path(key)).await {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Problem::internal(e)),
        }
    }
}
