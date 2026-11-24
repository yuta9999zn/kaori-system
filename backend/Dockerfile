# Một image cho mọi môi trường và cho cả hai vai (KAORI_ROLE=api|worker|all).
# Dựng từ thư mục backend/:  docker build -t kaori-server .
FROM rust:1-slim-bookworm AS build
# Commit của bản build, hiện ở /health và /ready:  docker build --build-arg KAORI_GIT_SHA=$(git rev-parse --short HEAD) .
ARG KAORI_GIT_SHA=dev
ENV KAORI_GIT_SHA=$KAORI_GIT_SHA
WORKDIR /src
COPY Cargo.toml Cargo.lock rustfmt.toml ./
COPY crates ./crates
# Migration được nhúng lúc biên dịch (`sqlx::migrate!`): nền và từng module.
COPY migrations ./migrations
COPY modules ./modules
RUN cargo build --release --locked -p kaori-server

FROM debian:bookworm-slim
# Chạy bằng người dùng không có quyền quản trị; hệ tệp của image không cần ghi.
RUN useradd --system --uid 10001 --no-create-home kaori
COPY --from=build /src/target/release/kaori-server /usr/local/bin/kaori-server
USER kaori
ENV KAORI_BIND=0.0.0.0:8090
EXPOSE 8090
ENTRYPOINT ["/usr/local/bin/kaori-server"]
