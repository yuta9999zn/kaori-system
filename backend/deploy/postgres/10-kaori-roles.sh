#!/usr/bin/env bash
# Chạy MỘT lần khi khởi tạo cơ sở dữ liệu trống. Ba tài khoản:
#   POSTGRES_USER     chủ, có quyền DDL: chỉ `kaori-server migrate` dùng.
#   kaori_app         tài khoản ứng dụng, không vượt RLS (giao dịch tenant).
#   kaori_admin_app   thuộc vai kaori_admin, không vượt RLS; chỉ giao dịch quản trị
#                     và hàng đợi (migration 0155). Cả hai không phải superuser.
set -euo pipefail
psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" \
  -v app_pw="$KAORI_APP_DB_PASSWORD" -v admin_pw="$KAORI_ADMIN_DB_PASSWORD" <<'SQL'
CREATE ROLE kaori_app LOGIN PASSWORD :'app_pw' NOSUPERUSER NOBYPASSRLS;
CREATE ROLE kaori_admin NOLOGIN NOSUPERUSER NOBYPASSRLS;
GRANT kaori_app TO kaori_admin;
CREATE ROLE kaori_admin_app LOGIN PASSWORD :'admin_pw' NOSUPERUSER NOBYPASSRLS IN ROLE kaori_admin;
SQL
