//! Sổ đăng ký module nghiệp vụ (BASE B5). `tools/new-module` thêm dòng vào
//! [`all`]. Gỡ một module: xem [`RETIRED_MODULE_MIGRATIONS`].

use std::sync::LazyLock;

use kaori_core::Problem;
use kaori_module::{Module, Registry};

/// Các module được biên dịch vào tiến trình.
fn all() -> Vec<Box<dyn Module>> {
    vec![
        // new-module: thêm module ở đây
        Box::new(kaori_mod_rivals::Rivals),
        Box::new(kaori_mod_sample::Sample),
    ]
}

/// Dịch vụ của module dựng từ cấu hình lúc khởi động (cổng trong `kaori-infra`).
/// Bí mật đọc ở đây; module chỉ nhận bộ nối đã dựng, không nhận kho bí mật.
pub async fn services(
    cfg: &kaori_core::Config,
    secrets: &dyn kaori_infra::SecretStore,
) -> Result<kaori_module::Services, Problem> {
    let mut b = kaori_module::Services::builder();
    // Nguồn thời tiết của `rivals` (PLAN-RIVALS D29). Gói trả phí cần khoá: đọc
    // không được (thiếu hay kho lỗi) là lỗi khởi động, không hạ cấp lặng lẽ. API
    // miễn phí (phi thương mại) không nhận khoá nên không đọc.
    let key = match &cfg.weather {
        Some(w) if !w.noncommercial => Some(secrets.get("weather/open_meteo_api_key").await?),
        _ => None,
    };
    if let Some(w) = kaori_infra::weather::from_config(cfg.weather.as_ref(), key)? {
        b = b.insert("rivals", w)?;
    }
    let services = b.build();
    registry()
        .map_err(|p| Problem::internal_msg(p.source_chain().unwrap_or_default()))?
        .check_services(&services)?;
    Ok(services)
}

/// Số hiệu migration của các module đã gỡ có chủ ý (đã chạy ở cơ sở dữ liệu
/// nào đó). Gỡ module: xoá dòng của nó ở [`all`] và thêm số hiệu migration của
/// nó vào đây; thiếu thì `kaori-server migrate` dừng với lỗi nêu số hiệu.
pub const RETIRED_MODULE_MIGRATIONS: &[i64] = &[];

static REGISTRY: LazyLock<Result<Registry, Problem>> = LazyLock::new(|| Registry::new(all()));

/// Sổ đăng ký đã kiểm quy ước. `main` dừng tiến trình khi sổ sai; kiểm thử
/// `the_module_registry_is_valid` canh điều đó ở CI.
pub fn registry() -> Result<&'static Registry, &'static Problem> {
    REGISTRY.as_ref()
}

/// Bộ chạy migration của nền cộng các module (`kaori-server migrate`, kiểm thử).
pub async fn migrator() -> Result<kaori_db::Migrator, Problem> {
    let reg = registry().map_err(|p| Problem::internal_msg(p.source_chain().unwrap_or_default()))?;
    kaori_db::migrator(&reg.migrations()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_module_registry_is_valid() {
        let reg = registry().unwrap_or_else(|p| panic!("{:?}", p.source_chain()));
        assert!(reg.modules().any(|m| m.name() == "sample"));
    }

    fn config(pairs: &[(&str, &str)]) -> kaori_core::Config {
        let pairs: Vec<(String, String)> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        kaori_core::Config::from_lookup(|k| pairs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone()))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    #[tokio::test]
    async fn the_weather_source_is_built_only_from_typed_config_and_the_paid_plan_needs_its_key() {
        let none = kaori_infra::MemorySecrets::default();
        let with_key = kaori_infra::MemorySecrets::new(&[("weather/open_meteo_api_key", "k")]);
        let off = services(&config(&[]), &none).await;
        assert!(off.is_ok(), "tắt thì không cần khoá");
        let paid = config(&[("KAORI_WEATHER", "open-meteo")]);
        assert!(
            services(&paid, &none).await.is_err(),
            "gói trả phí thiếu khoá: dừng khởi động"
        );
        assert!(services(&paid, &with_key).await.is_ok());
        let free = config(&[("KAORI_WEATHER", "open-meteo"), ("KAORI_WEATHER_NONCOMMERCIAL", "true")]);
        assert!(services(&free, &none).await.is_ok(), "phi thương mại không đọc khoá");
    }

    #[tokio::test]
    async fn the_merged_migrator_runs_core_then_module_migrations() {
        let m = migrator().await.unwrap_or_else(|p| panic!("{:?}", p.source_chain()));
        let versions: Vec<i64> = m.iter().map(|x| x.version).collect();
        assert!(versions.windows(2).all(|w| w[0] < w[1]), "tăng dần, không trùng");
        let first_module = versions
            .iter()
            .position(|v| *v >= kaori_db::MODULE_MIGRATION_MIN)
            .unwrap_or(versions.len());
        assert_eq!(first_module, kaori_db::MIGRATOR.iter().count(), "nền chạy trước module");
        assert!(versions.len() > first_module, "có migration của module mẫu");
    }
}
