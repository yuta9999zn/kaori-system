# `infrastructure/clickhouse/` — ClickHouse cluster (P15-S10)

> **Status:** skeleton folder. **Sprint P15-S10** (Phase 1.5 Sprint 10) deploys; not Phase 1.
> **Decision:** ADR-0012 — Postgres + ClickHouse polyglot persistence.
> **Used by:** `services/data-pipeline/data_plane/silver/` (Silver tier columnar) + observability (OTel trace storage warm 90 days) + `services/economics/` (NOV time-series) + `services/adoption-intel/` (signal events aggregation).

## Why Phase 1.5, not Phase 1

Phase 1 dùng Postgres only cho mọi workload (giảm ops cost). ClickHouse onboard khi:
- Trace volume > 10M span/tháng (Phase 1.5 estimate)
- Workflow execution metrics > 10K row/giờ
- NOV time-series cần group-by aggregation nhanh

Phase 1 pilot Olist ~10K events → Postgres còn handle dễ.

## Phase 1.5 layout

```
infrastructure/clickhouse/
├── README.md                     ← this file
├── docker-compose.yml            (P15-S10) — 1-shard 1-replica dev
├── helm/                         (P15-S10) — Altinity Operator + 3 nodes (sharded + replicated) prod
├── schemas/                      (P15-S10) — Silver tier table DDL
│   ├── silver_pipeline_rows.sql  ← partitioned by tenant_id + month
│   ├── otel_traces.sql           ← TTL 90 days
│   ├── otel_metrics.sql
│   ├── workflow_executions.sql
│   ├── adoption_events.sql
│   └── nov_time_series.sql
└── migrations/                   ← versioned DDL changes
```

## Schema conventions (ADR-0013)

- Mọi bảng có `tenant_id` cột đầu tiên + `PARTITION BY tenant_id, toYYYYMM(ts)` + `ORDER BY (tenant_id, ts, ...)`.
- ClickHouse v23 chưa native RLS → service layer query rewriter ép `WHERE tenant_id = $1` khi build query (CI test `P1-MTNT-002` cover).
- Compression: `CODEC(ZSTD(3))` cho cột text dài; `CODEC(Delta, ZSTD)` cho timestamp.
- TTL native: `TTL ts + INTERVAL 90 DAY DELETE` cho trace; `TTL ts + INTERVAL 1 YEAR TO VOLUME 'cold'` cho NOV.

## Operational notes

- **Backup:** ClickHouse Operator backup tới MinIO daily, retention 30 ngày.
- **Replication:** ZooKeeper-coordinated (chia sẻ với Kafka ZK Phase 1, separate Phase 2).
- **Latency target:** P95 < 100ms cho query trên 100M-row table với good ORDER BY hit.

## Migration path từ Postgres

- Bảng v3 hiện đang Postgres (`silver_pipeline_rows`, etc.) → Phase 1.5 dual-write (Postgres + ClickHouse) → Phase 2 đọc từ ClickHouse only, retire Postgres bảng.
- Debezium connector (Postgres WAL → Kafka → ClickHouse) — option 1.
- Application-layer dual write — option 2 (đơn giản hơn cho 1 dev).

## References

- ADR-0012 (`docs/adr/0012-postgres-clickhouse-polyglot-persistence.md`)
- ADR-0013 (`docs/adr/0013-rls-multi-tenancy-formalize-v4.md`) — query rewriter requirement
- `docs/strategic/PIPELINE_UNIFIED.md` Phần 3.6 (Silver storage Apache Parquet) + Stage 8 (Gold)
- `docs/BACKLOG_V4.md` P15-S10 (Silver migration)
- Runbook (Phase 2): `docs/runbooks/clickhouse-replication-lag.md` (TBD)
