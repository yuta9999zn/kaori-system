"""Dữ liệu cho các khối trang chủ theo bộ thiết kế NEXUS (2026-08-04).

Bản thiết kế có 13 khối; 6 khối trong đó (bản đồ theo vùng, giám sát mô hình
AI, cảnh báo hệ thống, việc sắp tới, dự án đang chạy, mức dùng tài nguyên)
chưa có endpoint nào phục vụ. File này gom đúng 6 khối đó vào MỘT lần gọi —
trang chủ đã có 7 query rồi, thêm 6 query nữa là 13 request mỗi lần mở màn.

Nguyên tắc giữ nguyên như phần còn lại của trang chủ: **đọc bảng thật, không
bịa**. Khối nào không có dữ liệu thì trả mảng rỗng để giao diện nói "chưa có"
— chứ không trả số mẫu (K-3). Mỗi khối đọc độc lập, một khối hỏng không kéo
sập cả màn (tenet 13).

Nguồn từng khối:
  regions    ← gold_aggregates, khoá 'region.<slug>.<chỉ số>'
  ai_monitor ← llm_models (danh sách) + ai_decision_audit (lưu lượng, độ trễ)
  alerts     ← alert_rules + alert_events (lần kích hoạt gần nhất mỗi luật)
  events     ← workflow_approvals đang chờ (việc sắp phải xử lý, kèm hạn SLA)
  projects   ← dossier + dossier_report (điểm sẵn sàng)
  resources  ← gold_aggregates, khoá 'resource.<slug>.<chỉ số>'

`gold_aggregates` là bảng khoá-giá trị sẵn có của tầng Gold; dùng lại nó thay
vì đẻ bảng mới cho từng con số trên màn hình.
"""
from __future__ import annotations

from typing import Annotated
from uuid import UUID

import structlog
from fastapi import APIRouter, Header

from ..shared.db import acquire_for_tenant

log = structlog.get_logger()
router = APIRouter()

# Nhãn tiếng Việt cho slug vùng/tài nguyên. Chỉ là chuyện hiển thị nên để ở
# đây; con số vẫn đến từ DB.
_REGION_LABELS = {
    "north_america": "Bắc Mỹ", "europe": "Châu Âu", "asia_pacific": "Châu Á - TBD",
    "south_america": "Nam Mỹ", "africa": "Châu Phi", "vietnam": "Việt Nam",
}
_RESOURCE_LABELS = {
    "cpu": "CPU", "memory": "Bộ nhớ", "storage": "Lưu trữ", "network": "Mạng",
}


def _group_metrics(rows: list, prefix: str) -> dict[str, dict[str, float]]:
    """'region.europe.active_users' → {'europe': {'active_users': 6392.0}}."""
    out: dict[str, dict[str, float]] = {}
    for r in rows:
        parts = str(r["metric_key"]).split(".")
        if len(parts) != 3 or parts[0] != prefix:
            continue
        out.setdefault(parts[1], {})[parts[2]] = float(r["metric_value"])
    return out


@router.get("/dashboard/widgets")
async def dashboard_widgets(
    x_enterprise_id: Annotated[str, Header()],
):
    """Mọi khối trang chủ chưa có endpoint riêng, trong một lần gọi."""
    enterprise_id = UUID(x_enterprise_id)

    async with acquire_for_tenant(enterprise_id) as conn:
        metric_rows = await conn.fetch(
            """SELECT metric_key, metric_value
                 FROM gold_aggregates
                WHERE enterprise_id = $1
                  AND (metric_key LIKE 'region.%' OR metric_key LIKE 'resource.%'
                       OR metric_key LIKE 'revenue.%' OR metric_key LIKE 'ai.%')""",
            enterprise_id)

        # Lưu lượng + độ trễ có thật từ nhật ký gọi AI (K-6 ghi mọi lần gọi).
        model_rows = await conn.fetch(
            """SELECT m.display_name, m.provider, m.status,
                      COUNT(a.audit_id)                       AS calls,
                      AVG(a.latency_ms)                       AS avg_latency_ms,
                      AVG(CASE WHEN a.output_validated THEN 1.0 ELSE 0.0 END) AS ok_rate
                 FROM llm_models m
                 LEFT JOIN ai_decision_audit a
                        ON a.model_version = m.model_id
                       AND a.enterprise_id = $1
                       AND a.created_at > NOW() - INTERVAL '30 days'
                WHERE m.status = 'active'
                GROUP BY m.display_name, m.provider, m.status
                HAVING COUNT(a.audit_id) > 0
                ORDER BY calls DESC
                LIMIT 6""",
            enterprise_id)

        alert_rows = await conn.fetch(
            """SELECT r.name, r.metric_type, r.threshold_value, r.operator,
                      e.metric_value, e.fired_at
                 FROM alert_rules r
                 LEFT JOIN LATERAL (
                     SELECT metric_value, fired_at
                       FROM alert_events
                      WHERE rule_id = r.rule_id AND NOT suppressed
                      ORDER BY fired_at DESC LIMIT 1
                 ) e ON TRUE
                WHERE r.enterprise_id = $1 AND r.is_active AND r.deleted_at IS NULL
                ORDER BY e.fired_at DESC NULLS LAST
                LIMIT 6""",
            enterprise_id)

        event_rows = await conn.fetch(
            """SELECT a.reason_prompt, a.gate_kind, a.sla_minutes, a.created_at,
                      a.created_at + (a.sla_minutes || ' minutes')::interval AS due_at
                 FROM workflow_approvals a
                WHERE a.enterprise_id = $1 AND a.status = 'pending'
                ORDER BY due_at
                LIMIT 5""",
            enterprise_id)

        # Lưu lượng gọi AI theo giờ (24 giờ gần nhất) → đường sóng trong khối
        # giám sát. Giờ nào không có lượt gọi vẫn phải có điểm 0, nếu không
        # đường sẽ nối tắt qua khoảng trống và nhìn như lưu lượng liên tục.
        calls_series = await conn.fetch(
            """WITH hours AS (
                   SELECT generate_series(
                       DATE_TRUNC('hour', NOW()) - INTERVAL '23 hours',
                       DATE_TRUNC('hour', NOW()), INTERVAL '1 hour') AS h
               )
               SELECT hours.h AS bucket, COUNT(a.audit_id) AS calls
                 FROM hours
                 LEFT JOIN ai_decision_audit a
                        ON DATE_TRUNC('hour', a.created_at) = hours.h
                       AND a.enterprise_id = $1
                GROUP BY hours.h ORDER BY hours.h""",
            enterprise_id)

        # Trạng thái hệ thống — tỷ lệ chạy trót lọt 7 ngày, tính trên lần chạy
        # thật chứ không phải một con "uptime" tự khai.
        health_row = await conn.fetchrow(
            """SELECT COUNT(*)                                        AS total,
                      COUNT(*) FILTER (WHERE status = 'done')         AS ok,
                      COUNT(*) FILTER (WHERE status = 'error')        AS failed,
                      MAX(COALESCE(completed_at, started_at))         AS last_at
                 FROM analysis_runs
                WHERE enterprise_id = $1
                  AND COALESCE(started_at, NOW()) > NOW() - INTERVAL '7 days'""",
            enterprise_id)

        project_rows = await conn.fetch(
            """SELECT d.dossier_id, d.name_vi, d.stage, d.status,
                      (SELECT COUNT(*) FROM dossier_member m
                        WHERE m.dossier_id = d.dossier_id) AS member_count,
                      (SELECT r.readiness FROM dossier_report r
                        WHERE r.dossier_id = d.dossier_id
                        ORDER BY r.created_at DESC LIMIT 1) AS readiness
                 FROM dossier d
                WHERE d.enterprise_id = $1 AND d.deleted_at IS NULL
                ORDER BY d.created_at DESC
                LIMIT 5""",
            enterprise_id)

    metrics = list(metric_rows)
    regions_raw = _group_metrics(metrics, "region")
    resources_raw = _group_metrics(metrics, "resource")
    flat = {str(r["metric_key"]): float(r["metric_value"]) for r in metrics}

    regions = [{
        "slug": slug,
        "label_vi": _REGION_LABELS.get(slug, slug.replace("_", " ").title()),
        "active_users": int(v.get("active_users", 0)),
        "delta_pct": v.get("delta_pct"),
        # Toạ độ chấm trên bản đồ (0-100 theo chiều ngang/dọc của ảnh nền).
        "x_pct": v.get("x_pct"), "y_pct": v.get("y_pct"),
    } for slug, v in sorted(regions_raw.items(),
                            key=lambda kv: -kv[1].get("active_users", 0))]

    resources = [{
        "slug": slug,
        "label_vi": _RESOURCE_LABELS.get(slug, slug.title()),
        "usage_pct": v.get("usage_pct", 0.0),
        "delta_pct": v.get("delta_pct"),
    } for slug, v in resources_raw.items()]
    # Thứ tự cố định để lần tải nào cũng như nhau, không nhảy chỗ.
    _order = list(_RESOURCE_LABELS)
    resources.sort(key=lambda r: _order.index(r["slug"]) if r["slug"] in _order else 99)

    return {
        "regions": regions,
        "resources": resources,
        "revenue_breakdown": [
            {"slug": s, "label_vi": lbl, "value_vnd": flat.get(f"revenue.{s}.amount_vnd"),
             "delta_pct": flat.get(f"revenue.{s}.delta_pct")}
            for s, lbl in (("subscriptions", "Thuê bao"), ("services", "Dịch vụ"),
                           ("products", "Sản phẩm"))
            if flat.get(f"revenue.{s}.amount_vnd") is not None
        ],
        "system_status": {
            "runs_7d": int(health_row["total"] or 0),
            "ok_7d": int(health_row["ok"] or 0),
            "failed_7d": int(health_row["failed"] or 0),
            "ok_rate_pct": (
                round(float(health_row["ok"]) / float(health_row["total"]) * 100, 1)
                if health_row["total"] else None
            ),
            "last_run_at": health_row["last_at"].isoformat() if health_row["last_at"] else None,
        },
        "ai_monitor": {
            "models_active": int(flat.get("ai.models.active", len(model_rows))),
            "requests_per_min": flat.get("ai.requests.per_min"),
            "accuracy_pct": flat.get("ai.accuracy.pct"),
            "calls_series": [
                {"hour": r["bucket"].isoformat(), "calls": int(r["calls"])}
                for r in calls_series
            ],
            "models": [{
                "display_name": r["display_name"],
                "provider": r["provider"],
                "calls": int(r["calls"]),
                "avg_latency_ms": round(float(r["avg_latency_ms"]), 1) if r["avg_latency_ms"] is not None else None,
                "ok_rate_pct": round(float(r["ok_rate"]) * 100, 1) if r["ok_rate"] is not None else None,
            } for r in model_rows],
        },
        "alerts": [{
            "name": r["name"],
            "metric_type": r["metric_type"],
            "threshold": float(r["threshold_value"]) if r["threshold_value"] is not None else None,
            "value": float(r["metric_value"]) if r["metric_value"] is not None else None,
            # Vượt ngưỡng bao nhiêu phần trăm — dùng vẽ thanh tiến độ.
            "pct_of_threshold": (
                round(float(r["metric_value"]) / float(r["threshold_value"]) * 100, 1)
                if r["metric_value"] is not None and r["threshold_value"] else None
            ),
            "severity": (
                "high" if r["metric_value"] is not None and r["threshold_value"]
                and float(r["metric_value"]) >= float(r["threshold_value"]) else "medium"
            ),
            "fired_at": r["fired_at"].isoformat() if r["fired_at"] else None,
        } for r in alert_rows],
        "events": [{
            "title": r["reason_prompt"] or r["gate_kind"] or "Chờ duyệt",
            "gate_kind": r["gate_kind"],
            "due_at": r["due_at"].isoformat() if r["due_at"] else None,
            "created_at": r["created_at"].isoformat() if r["created_at"] else None,
        } for r in event_rows],
        "projects": [{
            "dossier_id": str(r["dossier_id"]),
            "name_vi": r["name_vi"],
            "stage": r["stage"],
            "status": r["status"],
            "member_count": int(r["member_count"]),
            "readiness_pct": round(float(r["readiness"]) * 100) if r["readiness"] is not None else None,
        } for r in project_rows],
    }
