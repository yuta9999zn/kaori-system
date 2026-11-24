# Postgres cho stack Rust ở máy lập trình (docker-compose.kaori.yml).
# Script tạo tài khoản được CHÉP vào image thay vì gắn thư mục: Docker Desktop
# trên một số máy không gắn được ổ chứa repo (exFAT).
FROM postgres:16-bookworm
COPY 10-kaori-roles.sh /docker-entrypoint-initdb.d/10-kaori-roles.sh
