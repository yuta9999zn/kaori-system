-- ===========================================================================
-- Seed dữ liệu DEMO cho trang chủ (biểu đồ + KPI) của MỘT tenant.
-- ---------------------------------------------------------------------------
-- Vì sao seed vào DB chứ không nhét số vào giao diện: trang chủ phải chạy
-- đúng đường dữ liệu thật (endpoint → SQL → render). Nhét số cứng vào FE thì
-- màn hình đẹp nhưng KHÔNG chứng minh được đường dữ liệu chạy, và tới lúc
-- cắm dữ liệu thật lại vỡ. Seed ở đây đi qua đúng bảng mà endpoint đọc:
--
--   nov_monthly_digests        → GET /economics/nov/trend   (biểu đồ vùng lớn)
--   gold_features              → GET /dashboard/north-star  (3 ô KPI đầu)
--   enterprise_monthly_billing → GET /billing/summary       (vòng tròn hạn mức)
--   dossier_report             → GET /dossiers              (thanh sẵn sàng)
--
-- Chạy:
--   docker exec -i kaorisystem-postgres-1 psql -U kaori -d kaori \
--     -v ent="'3d1c1a53-f924-41fa-a4ce-defade00e898'" -f - < scripts/seed_demo_dashboard.sql
--
-- Gỡ sạch: xem khối DELETE ở cuối file (đang comment).
--
-- MỌI dòng seed đều mang dấu nhận biết để xoá lại được:
--   nov_monthly_digests.notes = 'DEMO_SEED'
--   gold_features.customer_external_id LIKE 'DEMO-%'
-- ===========================================================================

\set ON_ERROR_STOP on

-- RLS: mọi bảng dưới đây đều lọc theo app.current_enterprise_id (K-1).
SELECT set_config('app.current_enterprise_id', trim(both '''' from :'ent'), false);

-- ── 1. Giá trị ròng AI theo tháng — 8 tháng gần nhất ───────────────────────
-- Câu chuyện số liệu cố ý có thật: tháng đầu ÂM (chi phí triển khai lớn hơn
-- giá trị thu được), hoà vốn ở tháng 3, rồi tăng dần. Một đường tăng đều từ
-- đầu là thứ không doanh nghiệp nào có thật, và nhìn là biết bịa.
INSERT INTO nov_monthly_digests (
  enterprise_id, month_start, revenue_vnd, cost_vnd, nov_vnd,
  revenue_method, revenue_confidence,
  people_cost_vnd, ai_cost_vnd, infra_cost_vnd, integration_cost_vnd, notes
)
SELECT
  :ent::uuid,
  (DATE_TRUNC('month', NOW()) - (n || ' months')::interval)::date,
  rev, cost, rev - cost,
  'pre_post', conf,
  ROUND(cost * 0.55, 4), ROUND(cost * 0.18, 4),
  ROUND(cost * 0.15, 4), ROUND(cost * 0.12, 4),
  'DEMO_SEED'
FROM (VALUES
  (7, 62000000.0000,  96000000.0000, 0.6200),
  (6, 118000000.0000, 104000000.0000, 0.6500),
  (5, 176000000.0000, 112000000.0000, 0.7000),
  (4, 214000000.0000, 118000000.0000, 0.7200),
  (3, 268000000.0000, 126000000.0000, 0.7500),
  (2, 331000000.0000, 133000000.0000, 0.7800),
  (1, 402000000.0000, 141000000.0000, 0.8100),
  (0, 486000000.0000, 149000000.0000, 0.8400)
) AS t(n, rev, cost, conf)
ON CONFLICT (enterprise_id, month_start) DO UPDATE
  SET revenue_vnd = EXCLUDED.revenue_vnd,
      cost_vnd    = EXCLUDED.cost_vnd,
      nov_vnd     = EXCLUDED.nov_vnd,
      notes       = 'DEMO_SEED';

-- ── 2. Khách hàng có doanh thu rủi ro → 3 ô KPI North Star ────────────────
-- K-11: đơn vị tính tiền là COUNT(DISTINCT customer_external_id), nên số
-- khách ở đây cũng chính là số dùng cho hạn mức ở bước 3 — hai ô trên trang
-- chủ phải khớp nhau, lệch là người dùng phát hiện ngay.
DELETE FROM gold_features
 WHERE enterprise_id = :ent::uuid AND customer_external_id LIKE 'DEMO-%';

INSERT INTO gold_features (
  enterprise_id, customer_external_id, revenue_at_risk, last_purchase_at,
  total_purchases, purchase_count, avg_purchase_value,
  is_actioned, actioned_at, computed_at
)
SELECT
  :ent::uuid,
  'DEMO-' || LPAD(i::text, 4, '0'),
  -- rủi ro trải từ ~2 triệu tới ~58 triệu, không phải một con số lặp lại
  ROUND((2000000 + (i * 137) % 56000000)::numeric, 4),
  NOW() - ((i % 90) || ' days')::interval,
  ROUND((8000000 + (i * 911) % 120000000)::numeric, 4),
  3 + (i % 17),
  ROUND((1500000 + (i * 331) % 9000000)::numeric, 4),
  (i % 3 = 0),                                   -- 1/3 số khách đã xử lý
  CASE WHEN i % 3 = 0 THEN NOW() - ((i % 20) || ' days')::interval END,
  NOW()
FROM generate_series(1, 42) AS i;

-- ── 3. Hạn mức khách trong tháng (K-11) → vòng tròn ──────────────────────
INSERT INTO enterprise_monthly_billing (
  enterprise_id, billing_month, unique_customers, quota, overage_count
)
SELECT :ent::uuid, DATE_TRUNC('month', NOW())::date, 42,
       COALESCE(sp.monthly_quota, 500), 0
FROM enterprises e
JOIN workspaces w         ON w.workspace_id = e.workspace_id
JOIN subscription_plans sp ON sp.plan_code  = w.plan_code
WHERE e.enterprise_id = :ent::uuid
ON CONFLICT (enterprise_id, billing_month) DO UPDATE
  SET unique_customers = EXCLUDED.unique_customers,
      quota            = EXCLUDED.quota;

-- ── 4. Báo cáo bộ hồ sơ → thanh điểm sẵn sàng ────────────────────────────
-- Chỉ seed cho bộ hồ sơ ĐÃ CÓ; không tự tạo bộ hồ sơ mới, vì bộ hồ sơ phải
-- gắn với tài liệu thật trong Kho mới có nghĩa.
INSERT INTO dossier_report (
  dossier_id, enterprise_id, readiness, coverage, claims, contradictions,
  risks, framework, next_steps, gaps, model, degraded
)
SELECT d.dossier_id, d.enterprise_id, 0.6400,
       '{"items":[],"present_count":4,"total_count":6,"missing_required":["cap_table"]}'::jsonb,
       '[]'::jsonb, '[]'::jsonb, '[]'::jsonb, '{}'::jsonb, '[]'::jsonb,
       '[{"kind":"demo","label_vi":"Dữ liệu demo","message":"Bản ghi seed để dựng giao diện — chạy Phân tích lại để có số thật."}]'::jsonb,
       'DEMO_SEED', true
FROM dossier d
WHERE d.enterprise_id = :ent::uuid AND d.deleted_at IS NULL
  AND NOT EXISTS (SELECT 1 FROM dossier_report r WHERE r.dossier_id = d.dossier_id);

UPDATE dossier SET status = 'ready'
 WHERE enterprise_id = :ent::uuid AND deleted_at IS NULL
   AND EXISTS (SELECT 1 FROM dossier_report r WHERE r.dossier_id = dossier.dossier_id);

-- ── Kiểm lại ──────────────────────────────────────────────────────────────
SELECT 'nov_months'      AS mục, COUNT(*)::text AS số FROM nov_monthly_digests WHERE enterprise_id = :ent::uuid
UNION ALL SELECT 'khach_rui_ro',  COUNT(*)::text FROM gold_features WHERE enterprise_id = :ent::uuid
UNION ALL SELECT 'da_xu_ly',      COUNT(*)::text FROM gold_features WHERE enterprise_id = :ent::uuid AND is_actioned
UNION ALL SELECT 'han_muc_thang', COUNT(*)::text FROM enterprise_monthly_billing WHERE enterprise_id = :ent::uuid
UNION ALL SELECT 'bao_cao_ho_so', COUNT(*)::text FROM dossier_report WHERE enterprise_id = :ent::uuid;

-- ===========================================================================
-- GỠ SEED (bỏ comment khi cần trả tenant về trạng thái sạch):
--   DELETE FROM nov_monthly_digests WHERE enterprise_id = :ent::uuid AND notes = 'DEMO_SEED';
--   DELETE FROM gold_features       WHERE enterprise_id = :ent::uuid AND customer_external_id LIKE 'DEMO-%';
--   DELETE FROM enterprise_monthly_billing WHERE enterprise_id = :ent::uuid;
--   DELETE FROM dossier_report      WHERE enterprise_id = :ent::uuid AND model = 'DEMO_SEED';
-- ===========================================================================
