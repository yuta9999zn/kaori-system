//! Cổng hạ tầng của backend Kaori.
//!
//! Mã nghiệp vụ chỉ nói chuyện với các cổng ở đây; nó không biết mình chạy
//! trên máy lập trình, một máy chủ đơn hay AWS. Mỗi cổng có bộ nối chạy tại
//! chỗ (trong crate này) và sẽ có bộ nối AWS khi có hạ tầng. Chọn bộ nối là
//! việc của cấu hình lúc khởi động (`kaori_core::Config`).
//!
//! - [`queue`]: `JobQueue` — hàng đợi việc nối vai `api` với vai `worker`.
//! - [`object_store`]: `ObjectStore` — kho tệp, khoá luôn có tiền tố tenant.
//! - [`secrets`]: `SecretStore` — nơi duy nhất lấy bí mật (K-18).
//! - [`worker`]: vòng chạy của vai `worker`, có thử lại và nhịp tim.
//! - [`contract`]: bộ kiểm thử hợp đồng mà mọi bộ nối phải qua.

pub mod contract;
pub mod events;
pub mod object_store;
pub mod queue;
pub mod secrets;
pub mod weather;
pub mod worker;

pub use events::{Envelope, Event, Subscriptions};
pub use object_store::{FsStore, MemoryStore, ObjectKey, ObjectStore, PutMode};
pub use queue::{
    retry_delay, DeadJob, Job, JobQueue, MemoryQueue, NewJob, QueueStats, EXPIRED_REASON, MAX_ATTEMPTS_CAP, MAX_DELAY,
    MAX_PAYLOAD_BYTES, MAX_VISIBILITY,
};
pub use secrets::{EnvSecrets, MemorySecrets, Secret, SecretStore};
