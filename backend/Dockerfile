# Một image cho mọi môi trường và cho cả hai vai (KAORI_ROLE=api|worker|all).
# Dựng từ thư mục backend/:  docker build -t kaori-server .
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock rustfmt.toml ./
COPY crates ./crates
RUN cargo build --release --locked -p kaori-server

FROM debian:bookworm-slim
# Chạy bằng người dùng không có quyền quản trị; hệ tệp của image không cần ghi.
RUN useradd --system --uid 10001 --no-create-home kaori
COPY --from=build /src/target/release/kaori-server /usr/local/bin/kaori-server
USER kaori
ENV KAORI_BIND=0.0.0.0:8090
EXPOSE 8090
ENTRYPOINT ["/usr/local/bin/kaori-server"]
