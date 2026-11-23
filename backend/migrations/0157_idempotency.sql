-- 0157 · Chống gửi trùng (K-13, BASE B4).
--
-- Bảng `idempotency_keys` của 0153 khoá theo pháp nhân nên không dùng được cho
-- nhân viên Kaori, và chưa có dòng nào (chưa có mã dùng nó). Dựng lại theo
-- chủ thể đăng nhập: mỗi (loại chủ thể, chủ thể, khoá) một dòng.
--
-- Một request mang `Idempotency-Key`:
-- - lần đầu: giữ chỗ (`in_progress`, khoá tới `locked_until`), chạy, lưu kết
--   quả thành công (`done`) hoặc xoá chỗ nếu thất bại (cho phép thử lại);
-- - gửi lại cùng nội dung: trả lại kết quả đã lưu, không chạy lần hai;
-- - gửi lại khoá cũ với nội dung khác: từ chối.
-- Dòng sống 24 giờ.

DROP TABLE IF EXISTS idempotency_keys;

CREATE TABLE idempotency_keys (
    subject_kind    text        NOT NULL CHECK (subject_kind IN ('user', 'platform_admin')),
    subject_id      uuid        NOT NULL,
    key             text        NOT NULL CHECK (key ~ '^[A-Za-z0-9_.:-]{8,200}$'),
    method          text        NOT NULL,
    path            text        NOT NULL,
    request_sha256  text        NOT NULL CHECK (request_sha256 ~ '^[0-9a-f]{64}$'),
    state           text        NOT NULL CHECK (state IN ('in_progress', 'done')),
    locked_until    timestamptz NOT NULL,
    status_code     integer,
    -- Phần thân đã lưu để trả lại: `{ "data": …, "meta": {…} }`, hoặc NULL khi
    -- phản hồi không có thân. Phản hồi chứa bí mật thì không lưu (replayable = false).
    response        jsonb,
    replayable      boolean     NOT NULL DEFAULT true,
    created_at      timestamptz NOT NULL DEFAULT now(),
    expires_at      timestamptz NOT NULL,
    PRIMARY KEY (subject_kind, subject_id, key)
);
CREATE INDEX idempotency_keys_expiry_idx ON idempotency_keys (expires_at);

-- Lớp hạ tầng đọc ghi qua giao dịch quản trị; không mã nghiệp vụ nào chạm bảng này.
ALTER TABLE idempotency_keys ENABLE ROW LEVEL SECURITY;
CREATE POLICY idempotency_keys_admin ON idempotency_keys USING (kaori_is_admin()) WITH CHECK (kaori_is_admin());
GRANT SELECT, INSERT, UPDATE, DELETE ON idempotency_keys TO kaori_app;
