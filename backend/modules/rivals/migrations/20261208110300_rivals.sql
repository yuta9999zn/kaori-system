-- Module `rivals` (PLAN-RIVALS): theo dõi quán đối thủ qua số túi đá mỗi ngày.
--
-- Mọi bảng theo mẫu của bộ dựng module: tên bắt đầu bằng `rivals_`, có
-- `enterprise_id uuid NOT NULL`, RLS so `enterprise_id` với phạm vi pháp nhân
-- của phiên cả khi đọc lẫn khi ghi. Mã định danh do ứng dụng sinh (UUIDv7, K-21).
-- Khoá ngoại tới quán đi kèm `enterprise_id` (khoá ghép), nên một dòng không
-- thể trỏ tới quán của pháp nhân khác, kể cả khi mã nguồn quên lọc.

-- Một quán được theo dõi; `is_own` là quán của chính doanh nghiệp, dùng để
-- hiệu chỉnh tỉ lệ khách trên túi đá (RULE-RIVALS-01).
CREATE TABLE rivals_shops (
    id            uuid PRIMARY KEY,
    enterprise_id uuid NOT NULL REFERENCES enterprises (id),
    name          text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 200),
    is_own        boolean NOT NULL DEFAULT false,
    -- Hệ số riêng của quán so với tỉ lệ chung (cỡ túi, cách pha khác nhau).
    multiplier    numeric(8, 4) NOT NULL DEFAULT 1 CHECK (multiplier > 0 AND multiplier <= 100),
    -- Cách quán nhận đá (RULE-RIVALS-03): `daily` mỗi ngày một lần, ước tính
    -- theo ngày; `batch` vài ngày một đợt, chỉ ước tính và phân tích theo tuần.
    delivery      text NOT NULL DEFAULT 'batch' CHECK (delivery IN ('daily', 'batch')),
    note          text CHECK (note IS NULL OR length(note) <= 2000),
    archived_at   timestamptz,
    created_by    uuid NOT NULL REFERENCES users (id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (enterprise_id, id)
);

CREATE UNIQUE INDEX rivals_shops_name_uq ON rivals_shops (enterprise_id, lower(btrim(name)));

CREATE TRIGGER rivals_shops_touch BEFORE UPDATE ON rivals_shops
    FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();

-- Số liệu một quán trong một ngày. Có dòng với `bags = 0` là "đã ghi, không
-- nhận đá"; không có dòng là "không biết" (RULE-RIVALS-01). `customers` (số
-- khách thật) chỉ nhận cho quán mình: ứng dụng khoá dòng quán rồi mới kiểm khi
-- ghi, không cho bỏ cờ quán mình khi còn số khách, và mọi phép tính chỉ đọc
-- `customers` khi quán còn là quán mình.
CREATE TABLE rivals_daily (
    id            uuid PRIMARY KEY,
    enterprise_id uuid NOT NULL REFERENCES enterprises (id),
    shop_id       uuid NOT NULL,
    day           date NOT NULL,
    bags          integer NOT NULL CHECK (bags BETWEEN 0 AND 100000),
    customers     integer CHECK (customers IS NULL OR customers BETWEEN 0 AND 100000),
    note          text CHECK (note IS NULL OR length(note) <= 2000),
    entered_by    uuid NOT NULL REFERENCES users (id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (enterprise_id, shop_id) REFERENCES rivals_shops (enterprise_id, id),
    UNIQUE (shop_id, day)
);

CREATE INDEX rivals_daily_day_idx ON rivals_daily (enterprise_id, day);

CREATE TRIGGER rivals_daily_touch BEFORE UPDATE ON rivals_daily
    FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();

-- Một yếu tố có khoảng ngày: ngày lễ, kỳ nghỉ, khuyến mãi, sự kiện. `shop_id`
-- rỗng thì áp cho mọi quán. Dòng do hệ thống sinh mang `rule_key` (ví dụ
-- `jp:2026-05-06`), duy nhất trong pháp nhân: sinh lại không tạo trùng, kể cả
-- khi người dùng đã sửa tên hay ngày. Xoá dòng có `rule_key` chỉ đánh dấu
-- `dismissed`, để lần sinh sau không tạo lại; mọi câu đọc bỏ qua dòng đó.
CREATE TABLE rivals_factors (
    id            uuid PRIMARY KEY,
    enterprise_id uuid NOT NULL REFERENCES enterprises (id),
    kind          text NOT NULL CHECK (kind IN ('jp_holiday', 'jp_break', 'vn_holiday', 'promotion', 'event', 'other')),
    name          text NOT NULL CHECK (length(btrim(name)) BETWEEN 1 AND 200),
    start_day     date NOT NULL,
    end_day       date NOT NULL,
    shop_id       uuid,
    -- `generated`: đúng như hệ thống sinh; `manual`: người dùng tạo hoặc đã sửa.
    origin        text NOT NULL DEFAULT 'manual' CHECK (origin IN ('generated', 'manual')),
    rule_key      text CHECK (rule_key IS NULL OR rule_key ~ '^[a-z_]+(:[a-z0-9_-]+)+$'),
    dismissed     boolean NOT NULL DEFAULT false,
    note          text CHECK (note IS NULL OR length(note) <= 2000),
    created_by    uuid NOT NULL REFERENCES users (id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CHECK (end_day >= start_day AND end_day - start_day <= 365),
    CHECK (NOT dismissed OR rule_key IS NOT NULL),
    FOREIGN KEY (enterprise_id, shop_id) REFERENCES rivals_shops (enterprise_id, id)
);

CREATE INDEX rivals_factors_range_idx ON rivals_factors (enterprise_id, start_day, end_day);
CREATE UNIQUE INDEX rivals_factors_rule_uq ON rivals_factors (enterprise_id, rule_key)
    WHERE rule_key IS NOT NULL;

CREATE TRIGGER rivals_factors_touch BEFORE UPDATE ON rivals_factors
    FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();

-- Thời tiết một ngày ở vị trí trong cài đặt của pháp nhân. Lấy lại từ nguồn
-- không ghi đè dòng người dùng đã sửa tay (`manual`). `provisional`: số liệu
-- của những ngày gần đây hoặc dự báo, nguồn còn hiệu chỉnh: lần làm mới sau
-- (người dùng bấm) lấy lại.
CREATE TABLE rivals_weather (
    id            uuid PRIMARY KEY,
    enterprise_id uuid NOT NULL REFERENCES enterprises (id),
    day           date NOT NULL,
    temp_max      numeric(5, 2) CHECK (temp_max IS NULL OR temp_max BETWEEN -60 AND 70),
    temp_min      numeric(5, 2) CHECK (temp_min IS NULL OR temp_min BETWEEN -60 AND 70),
    precip_mm     numeric(6, 2) CHECK (precip_mm IS NULL OR precip_mm BETWEEN 0 AND 2000),
    weather_code  smallint CHECK (weather_code IS NULL OR weather_code BETWEEN 0 AND 99),
    -- `manual` (nhập tay) hoặc mã của nguồn đã cho số liệu (WeatherSource::origin).
    origin        text NOT NULL CHECK (origin ~ '^[a-z][a-z0-9_]{0,39}$'),
    provisional   boolean NOT NULL DEFAULT false,
    fetched_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    UNIQUE (enterprise_id, day)
);

CREATE TRIGGER rivals_weather_touch BEFORE UPDATE ON rivals_weather
    FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();

-- Cài đặt của pháp nhân, một dòng. Chưa có dòng thì dùng giá trị mặc định.
CREATE TABLE rivals_settings (
    id            uuid PRIMARY KEY,
    enterprise_id uuid NOT NULL UNIQUE REFERENCES enterprises (id),
    ratio_mode    text NOT NULL DEFAULT 'calibrated' CHECK (ratio_mode IN ('calibrated', 'manual')),
    -- Số khách trên một túi đá do người quản lý đặt.
    manual_ratio  numeric(8, 4) CHECK (manual_ratio IS NULL OR (manual_ratio > 0 AND manual_ratio <= 1000)),
    place_name    text CHECK (place_name IS NULL OR length(btrim(place_name)) BETWEEN 1 AND 200),
    latitude      numeric(8, 5) CHECK (latitude IS NULL OR latitude BETWEEN -90 AND 90),
    longitude     numeric(8, 5) CHECK (longitude IS NULL OR longitude BETWEEN -180 AND 180),
    timezone      text CHECK (timezone IS NULL OR timezone ~ '^[A-Za-z_]+(/[A-Za-z0-9_+-]+){0,2}$'),
    -- Lần làm mới thời tiết gần nhất: chặn gọi nguồn dồn dập (RIVALS.REFRESH_TOO_SOON).
    weather_refreshed_at timestamptz,
    -- Cửa sổ đếm lần tìm địa điểm (RIVALS.PLACES_TOO_MANY): mốc mở cửa sổ và số lần trong cửa sổ.
    places_window_start timestamptz,
    places_count  integer NOT NULL DEFAULT 0 CHECK (places_count >= 0),
    updated_by    uuid REFERENCES users (id),
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CHECK ((latitude IS NULL) = (longitude IS NULL) AND (latitude IS NULL) = (timezone IS NULL))
);

CREATE TRIGGER rivals_settings_touch BEFORE UPDATE ON rivals_settings
    FOR EACH ROW EXECUTE FUNCTION kaori_touch_updated_at();

ALTER TABLE rivals_shops ENABLE ROW LEVEL SECURITY;
CREATE POLICY rivals_shops_scope ON rivals_shops
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

ALTER TABLE rivals_daily ENABLE ROW LEVEL SECURITY;
CREATE POLICY rivals_daily_scope ON rivals_daily
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

ALTER TABLE rivals_factors ENABLE ROW LEVEL SECURITY;
CREATE POLICY rivals_factors_scope ON rivals_factors
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

ALTER TABLE rivals_weather ENABLE ROW LEVEL SECURITY;
CREATE POLICY rivals_weather_scope ON rivals_weather
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

ALTER TABLE rivals_settings ENABLE ROW LEVEL SECURITY;
CREATE POLICY rivals_settings_scope ON rivals_settings
    USING (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()))
    WITH CHECK (kaori_is_admin() OR enterprise_id = ANY (kaori_enterprise_scope()));

GRANT SELECT, INSERT, UPDATE, DELETE ON rivals_shops, rivals_daily, rivals_factors, rivals_weather, rivals_settings
    TO kaori_app;
