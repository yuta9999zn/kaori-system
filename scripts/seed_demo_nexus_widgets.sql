-- ===========================================================================
-- Seed DEMO cho 6 khối trang chủ theo bộ thiết kế NEXUS.
-- ---------------------------------------------------------------------------
-- Đi cùng scripts/seed_demo_dashboard.sql (khối KPI + biểu đồ doanh thu).
-- File này lo phần còn lại của ảnh thiết kế: bản đồ theo vùng, giám sát mô
-- hình AI, cảnh báo hệ thống, việc sắp tới, dự án, mức dùng tài nguyên.
--
-- Vẫn ghi vào BẢNG THẬT mà endpoint đọc (gold_aggregates, alert_rules,
-- alert_events, ai_decision_audit, dossier) chứ không nhét số vào giao diện:
-- có vậy mới chứng minh được đường dữ liệu chạy, và tới lúc thay bằng số
-- thật thì màn hình không phải sửa dòng nào.
--
-- Chạy:
--   docker exec -i kaorisystem-postgres-1 psql -U kaori -d kaori \
--     -v ent="'<enterprise_id>'" -f - < scripts/seed_demo_nexus_widgets.sql
--
-- Gỡ: khối DELETE ở cuối file. Mọi dòng đều nhận biết được:
--   gold_aggregates.metric_key có tiền tố region./resource./revenue./ai.
--   alert_rules.name bắt đầu 'DEMO · '
--   ai_decision_audit.request_id bắt đầu 'demo-seed-'
-- ===========================================================================

\set ON_ERROR_STOP on
SELECT set_config('app.current_enterprise_id', trim(both '''' from :'ent'), false);

-- ── 1. Số người dùng theo vùng (bản đồ) ───────────────────────────────────
-- x_pct/y_pct là vị trí chấm trên ảnh bản đồ, tính theo phần trăm chiều rộng
-- và chiều cao — để đổi ảnh nền không phải sửa toạ độ tuyệt đối.
DELETE FROM gold_aggregates
 WHERE enterprise_id = :ent::uuid
   AND (metric_key LIKE 'region.%' OR metric_key LIKE 'resource.%'
        OR metric_key LIKE 'revenue.%' OR metric_key LIKE 'ai.%');

INSERT INTO gold_aggregates (enterprise_id, metric_key, metric_value, computed_at)
VALUES
  (:ent::uuid, 'region.north_america.active_users', 8847,  NOW()),
  (:ent::uuid, 'region.north_america.delta_pct',    12.5,  NOW()),
  (:ent::uuid, 'region.north_america.x_pct',        22,    NOW()),
  (:ent::uuid, 'region.north_america.y_pct',        34,    NOW()),

  (:ent::uuid, 'region.europe.active_users',        6392,  NOW()),
  (:ent::uuid, 'region.europe.delta_pct',           8.7,   NOW()),
  (:ent::uuid, 'region.europe.x_pct',               49,    NOW()),
  (:ent::uuid, 'region.europe.y_pct',               29,    NOW()),

  (:ent::uuid, 'region.asia_pacific.active_users',  7541,  NOW()),
  (:ent::uuid, 'region.asia_pacific.delta_pct',     16.2,  NOW()),
  (:ent::uuid, 'region.asia_pacific.x_pct',         76,    NOW()),
  (:ent::uuid, 'region.asia_pacific.y_pct',         45,    NOW()),

  (:ent::uuid, 'region.south_america.active_users', 1247,  NOW()),
  (:ent::uuid, 'region.south_america.delta_pct',    4.3,   NOW()),
  (:ent::uuid, 'region.south_america.x_pct',        31,    NOW()),
  (:ent::uuid, 'region.south_america.y_pct',        70,    NOW()),

  (:ent::uuid, 'region.africa.active_users',        762,   NOW()),
  (:ent::uuid, 'region.africa.delta_pct',           2.1,   NOW()),
  (:ent::uuid, 'region.africa.x_pct',               53,    NOW()),
  (:ent::uuid, 'region.africa.y_pct',               60,    NOW()),

-- ── 2. Mức dùng tài nguyên (vòng tròn + danh sách) ────────────────────────
  (:ent::uuid, 'resource.cpu.usage_pct',      78,   NOW()),
  (:ent::uuid, 'resource.cpu.delta_pct',      12,   NOW()),
  (:ent::uuid, 'resource.memory.usage_pct',   65,   NOW()),
  (:ent::uuid, 'resource.memory.delta_pct',   8,    NOW()),
  (:ent::uuid, 'resource.storage.usage_pct',  89,   NOW()),
  (:ent::uuid, 'resource.storage.delta_pct',  15,   NOW()),
  (:ent::uuid, 'resource.network.usage_pct',  45,   NOW()),
  (:ent::uuid, 'resource.network.delta_pct',  -5,   NOW()),

-- ── 3. Ba nguồn doanh thu (dòng số phụ dưới biểu đồ) ──────────────────────
  (:ent::uuid, 'revenue.subscriptions.amount_vnd', 284700000, NOW()),
  (:ent::uuid, 'revenue.subscriptions.delta_pct',  12.3,      NOW()),
  (:ent::uuid, 'revenue.services.amount_vnd',      147500000, NOW()),
  (:ent::uuid, 'revenue.services.delta_pct',       11.7,      NOW()),
  (:ent::uuid, 'revenue.products.amount_vnd',      53800000,  NOW()),
  (:ent::uuid, 'revenue.products.delta_pct',       8.4,       NOW()),

-- ── 4. Ba số đầu khối giám sát AI ─────────────────────────────────────────
  (:ent::uuid, 'ai.models.active',    4,      NOW()),
  (:ent::uuid, 'ai.requests.per_min', 1284,   NOW()),
  (:ent::uuid, 'ai.accuracy.pct',     98.7,   NOW());

-- ── 5. Nhật ký gọi AI → bảng mô hình (lưu lượng + độ trễ THẬT tính từ đây) ─
-- request_id là kiểu uuid nên không gắn dấu nhận biết vào đó được; dùng
-- context_refs (jsonb) làm dấu, cũng là chỗ hợp lý hơn cho siêu dữ liệu.
--
-- KHÔNG xoá dòng cũ: ai_decision_audit là bảng append-only, có trigger
-- `ai_governance_block_mutation` chặn UPDATE/DELETE — nhật ký quyết định AI
-- (K-6) mà xoá được thì không còn là bằng chứng nữa. Vì thế chạy lại file
-- này sẽ KHÔNG nhân đôi dữ liệu: mệnh đề NOT EXISTS bên dưới bỏ qua nếu đã
-- có dòng seed. Muốn làm sạch thật thì phải dựng lại DB.
INSERT INTO ai_decision_audit (
  enterprise_id, request_id, task_kind, model_version, model_provider,
  prompt_hash, output_hash, confidence, output_validated,
  consent_external, pii_redacted, latency_ms,
  token_input_count, token_output_count, context_refs, created_at
)
SELECT
  :ent::uuid,
  gen_random_uuid(),
  'insights_feed',
  m.model_id,
  m.provider,
  md5(m.model_id || i::text), md5(i::text || m.model_id),
  0.9200,
  -- vài lần hỏng rải rác để tỉ lệ thành công không phải 100% tròn trịa
  (i % 37 <> 0),
  (m.provider <> 'ollama'),
  true,
  m.base_latency + (i * 7) % 400,
  600 + (i * 13) % 900,
  180 + (i * 11) % 300,
  '{"source":"DEMO_SEED"}'::jsonb,
  NOW() - ((i % 720) || ' minutes')::interval
FROM (VALUES
  ('qwen2.5:14b',      'ollama',    1180),
  ('claude-sonnet-5',  'anthropic',  740),
  ('gpt-4o',           'openai',     820),
  ('claude-haiku-4-5', 'anthropic',  410)
) AS m(model_id, provider, base_latency)
CROSS JOIN generate_series(1, 120) AS i
WHERE NOT EXISTS (
  SELECT 1 FROM ai_decision_audit
   WHERE enterprise_id = :ent::uuid
     AND context_refs @> '{"source":"DEMO_SEED"}'::jsonb);

-- ── 6. Cảnh báo hệ thống ──────────────────────────────────────────────────
DELETE FROM alert_events WHERE rule_id IN (
  SELECT rule_id FROM alert_rules WHERE enterprise_id = :ent::uuid AND name LIKE 'DEMO · %');
DELETE FROM alert_rules WHERE enterprise_id = :ent::uuid AND name LIKE 'DEMO · %';

-- alert_rules có CHECK chỉ cho metric_type = 'billing_quota_pct'. Ràng buộc
-- đó có chủ đích (hôm nay Kaori mới cảnh báo hạn mức khách theo K-11), nên
-- KHÔNG nới schema chỉ để có thêm dòng cho đẹp màn hình. Ba dòng dưới đây là
-- ba mốc cảnh báo thật của cùng một chỉ số: chạm 80%, chạm 95%, và vượt hạn.
WITH new_rules AS (
  INSERT INTO alert_rules (enterprise_id, name, description, metric_type,
                           operator, threshold_value, channel, is_active)
  VALUES
    (:ent::uuid, 'DEMO · Hạn mức khách chạm 80%',
     'Cảnh báo sớm để kịp nâng gói trước khi chạm trần',
     'billing_quota_pct', 'gte', 80, 'email', true),
    (:ent::uuid, 'DEMO · Hạn mức khách chạm 95%',
     'Sắp hết hạn mức tháng — quá 100% sẽ tính phí vượt',
     'billing_quota_pct', 'gte', 95, 'email', true),
    (:ent::uuid, 'DEMO · Vượt hạn mức tháng',
     'Đã vượt trần gói hiện tại, đang tính phí vượt',
     'billing_quota_pct', 'gte', 100, 'email', true)
  RETURNING rule_id, threshold_value
)
INSERT INTO alert_events (enterprise_id, rule_id, metric_type, metric_value,
                          threshold_value, operator, context, suppressed, fired_at)
SELECT :ent::uuid, r.rule_id, 'billing_quota_pct',
       CASE r.threshold_value WHEN 80 THEN 82 WHEN 95 THEN 96 ELSE 103 END,
       r.threshold_value, 'gte', '{"source":"DEMO_SEED"}'::jsonb, false,
       NOW() - (CASE r.threshold_value WHEN 80 THEN '12 minutes'
                                       WHEN 95 THEN '35 minutes'
                                       ELSE '2 hours' END)::interval
FROM new_rules r;

-- ── 7. Dự án đang chạy = các bộ hồ sơ, mỗi bộ một mức sẵn sàng ────────────
-- Bộ hồ sơ là thứ thật của sản phẩm; seed thêm 4 bộ để cột "dự án" có nội
-- dung như bản thiết kế, và mỗi bộ vẫn mở ra được trang chi tiết thật.
INSERT INTO dossier (enterprise_id, name_vi, stage, note)
SELECT :ent::uuid, v.name, v.stage, 'DEMO_SEED'
FROM (VALUES
  ('Gọi vốn vòng Series A 2026', 'series_a'),
  ('Hồ sơ mở rộng nhà máy Long An', 'seed'),
  ('Hồ sơ vay vốn ngân hàng BIDV', 'khac'),
  ('Gọi vốn cầu nối quý 4', 'pre_seed')
) AS v(name, stage)
WHERE NOT EXISTS (
  SELECT 1 FROM dossier d WHERE d.enterprise_id = :ent::uuid AND d.name_vi = v.name);

INSERT INTO dossier_report (dossier_id, enterprise_id, readiness, coverage, claims,
                            contradictions, risks, framework, next_steps, gaps,
                            model, degraded)
SELECT d.dossier_id, d.enterprise_id, v.readiness,
       '{"items":[],"present_count":0,"total_count":6,"missing_required":[]}'::jsonb,
       '[]'::jsonb, '[]'::jsonb, '[]'::jsonb, '{}'::jsonb, '[]'::jsonb,
       '[{"kind":"demo","label_vi":"Dữ liệu demo","message":"Bản ghi seed — chạy Phân tích để có số thật."}]'::jsonb,
       'DEMO_SEED', true
FROM dossier d
JOIN (VALUES
  ('Gọi vốn vòng Series A 2026',    0.8900),
  ('Hồ sơ mở rộng nhà máy Long An', 0.7600),
  ('Hồ sơ vay vốn ngân hàng BIDV',  0.6400),
  ('Gọi vốn cầu nối quý 4',         0.9100)
) AS v(name, readiness) ON v.name = d.name_vi
WHERE d.enterprise_id = :ent::uuid
  AND NOT EXISTS (SELECT 1 FROM dossier_report r WHERE r.dossier_id = d.dossier_id);

UPDATE dossier SET status = 'ready'
 WHERE enterprise_id = :ent::uuid AND note = 'DEMO_SEED';

-- ── Kiểm lại ──────────────────────────────────────────────────────────────
SELECT 'chi_so_gold' AS mục, COUNT(*)::text AS số FROM gold_aggregates WHERE enterprise_id = :ent::uuid
UNION ALL SELECT 'nhat_ky_goi_ai', COUNT(*)::text FROM ai_decision_audit WHERE enterprise_id = :ent::uuid AND context_refs @> '{"source":"DEMO_SEED"}'::jsonb
UNION ALL SELECT 'luat_canh_bao',  COUNT(*)::text FROM alert_rules WHERE enterprise_id = :ent::uuid AND name LIKE 'DEMO · %'
UNION ALL SELECT 'bo_ho_so',       COUNT(*)::text FROM dossier WHERE enterprise_id = :ent::uuid AND deleted_at IS NULL;

-- ===========================================================================
-- GỠ SEED:
--   DELETE FROM gold_aggregates WHERE enterprise_id = :ent::uuid
--     AND (metric_key LIKE 'region.%' OR metric_key LIKE 'resource.%'
--          OR metric_key LIKE 'revenue.%' OR metric_key LIKE 'ai.%');
--   (ai_decision_audit KHÔNG xoá được — append-only theo K-6; muốn sạch phải dựng lại DB)
--   DELETE FROM alert_events WHERE rule_id IN (SELECT rule_id FROM alert_rules
--     WHERE enterprise_id = :ent::uuid AND name LIKE 'DEMO · %');
--   DELETE FROM alert_rules WHERE enterprise_id = :ent::uuid AND name LIKE 'DEMO · %';
--   DELETE FROM dossier_report WHERE enterprise_id = :ent::uuid AND model = 'DEMO_SEED';
--   DELETE FROM dossier WHERE enterprise_id = :ent::uuid AND note = 'DEMO_SEED';
-- ===========================================================================
