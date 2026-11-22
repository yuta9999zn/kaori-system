---
code: API-CUSTOMER
title: "API: Khách hàng và đối tác"
doc_type: registry
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/api.md + docs/source/data/modules/CUSTOMER.json
hash: sha256:70dce5762c8df35788f35dbd284d8b966e20510fb43730361c2a7e01155a302e
---

# API: Khách hàng và đối tác

| Mục | Nội dung |
|---|---|
| Phân hệ | Khách hàng và đối tác (CUSTOMER) |
| Tài liệu liên quan | [API](API.md) · [FDD-CUSTOMER](FDD-CUSTOMER.md) · [ERR-LOG](ERR-LOG.md) |

Có **9** endpoint trong 2 nhóm.

### Customers & Vendors

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/customer-contracts` | List Customer Contracts | AI Orchestrator |
| `GET` | `/customers` | List Customers | AI Orchestrator |
| `GET` | `/customers/{customer_id}` | Get Customer | AI Orchestrator |
| `GET` | `/vendor-contracts` | List Vendor Contracts | AI Orchestrator |
| `GET` | `/vendors` | List Vendors | AI Orchestrator |
| `GET` | `/vendors/{vendor_id}` | Get Vendor | AI Orchestrator |

### North Star

| Method | Path | Tóm tắt | Service hiện tại |
|---|---|---|---|
| `GET` | `/customers/at-risk` | List At Risk Customers | AI Orchestrator |
| `POST` | `/customers/{customer_external_id}/action` | Upsert Customer Action | AI Orchestrator |
| `GET` | `/dashboard/north-star` | North Star Tile | AI Orchestrator |
