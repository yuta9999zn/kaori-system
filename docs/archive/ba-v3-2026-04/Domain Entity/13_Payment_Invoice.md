---
sidebar_position: 13
title: Payment & Invoice
description: payment_methods, payment_transactions, refund_transactions, subscription_changes
tags: ['payment', 'invoice', 'stripe', 'vnpay']
---

# 13 — Payment & Invoice

**Schema:** `billing` (cùng schema với Billing/Subscription — entity riêng để gom logic payment)
**Owner:** Java backend
**Phase:** Phase 1 (basic subscription), Phase 2 (e-invoice VN, multi-payment methods)

Entities cho Payment Methods, Invoices (refined), Subscription Lifecycle events. Invoices chính đã định nghĩa ở [03_Billing_Subscription.md](./03_Billing_Subscription.md) §invoices.

Áp dụng: **AP-6** (card_token hash), **AP-7** (amount NUMERIC), **AP-8** (provider lookup).

---

## Entity list

| # | Entity | Type | Mutability |
|---|--------|------|-----------|
| 1 | `payment_methods` | aggregate | Mutable (soft delete) |
| 2 | `payment_transactions` | event log | Append-only |
| 3 | `refund_transactions` | event log | Append-only |
| 4 | `subscription_changes` | event log | Append-only |

---

### 1. payment_methods

**Purpose:** Phương thức thanh toán user đã lưu. KHÔNG lưu card number plaintext — chỉ token từ provider.
**Antipatterns áp dụng:** **AP-6** (provider_token_encrypted), **AP-8** (provider_code lookup)

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| user_id | UUID FK | Person who added |
| method_type | VARCHAR(30) | CREDIT_CARD / DEBIT_CARD / BANK_TRANSFER / VIETQR / MOMO / VNPAY / ZALOPAY (AP-8) |
| provider | VARCHAR(30) | STRIPE / VNPAY / MOMO / ZALOPAY (AP-8) |
| provider_token_encrypted | BYTEA | AES-GCM encrypted token từ provider (AP-6) |
| card_last_four | CHAR(4) | Hiển thị "**** 4242" |
| card_brand | VARCHAR(20) | VISA/MASTER/JCB (nếu card) |
| expiry_month | SMALLINT | — |
| expiry_year | SMALLINT | — |
| cardholder_name | VARCHAR(200) | — |
| is_default | BOOLEAN | Default per enterprise |
| is_active | BOOLEAN | Soft delete |
| verified_at | TIMESTAMPTZ | Last CVV check pass |
| created_at, updated_at | TIMESTAMPTZ | — |

**Constraint:**
- UNIQUE `(enterprise_id, is_default=true)` — 1 default/enterprise (partial index)
- KHÔNG store CVV, card number plaintext
- Token rotation khi expire

### 2. payment_transactions

**Purpose:** Log mọi charge/capture qua provider. Append-only.
**Antipatterns áp dụng:** **AP-7** (amount NUMERIC), immutable

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| invoice_id | UUID FK | FK → invoices |
| payment_method_id | UUID FK | — |
| provider | VARCHAR(30) | Snapshot của provider |
| provider_transaction_id | VARCHAR(200) | External ID |
| amount_vnd | NUMERIC(14,2) | **AP-7** |
| currency | CHAR(3) | VND/USD (ISO 4217) |
| status | VARCHAR(20) | PENDING/AUTHORIZED/CAPTURED/FAILED/DISPUTED |
| failure_code | VARCHAR(50) | Nếu FAILED: insufficient_funds, card_declined... |
| failure_message | TEXT | — |
| idempotency_key | VARCHAR(100) | Stripe-style idempotency (unique) |
| raw_response | JSONB | Full provider response (for debug) |
| initiated_at | TIMESTAMPTZ | — |
| completed_at | TIMESTAMPTZ | — |

**Unique:** `idempotency_key` — chống double-charge khi client retry.
**Index:** `(invoice_id, status)`, `(enterprise_id, initiated_at DESC)`.

### 3. refund_transactions

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| original_transaction_id | UUID FK | — |
| invoice_id | UUID FK | — |
| amount_vnd | NUMERIC(14,2) | **AP-7** — có thể partial |
| reason | VARCHAR(500) | Required |
| approved_by | UUID FK | Platform Admin (nếu large refund) |
| status | VARCHAR(20) | PENDING/COMPLETED/FAILED |
| provider_refund_id | VARCHAR(200) | External |
| initiated_at | TIMESTAMPTZ | — |
| completed_at | TIMESTAMPTZ | — |

### 4. subscription_changes — Event log

**Purpose:** Log mọi thay đổi subscription (upgrade, downgrade, pause, cancel). Append-only.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID PK | — |
| enterprise_id | UUID FK | — |
| subscription_id | UUID FK | FK → enterprise_subscriptions |
| change_type | VARCHAR(30) | UPGRADE/DOWNGRADE/PAUSE/RESUME/CANCEL/RENEW |
| from_plan_code | VARCHAR(50) | — |
| to_plan_code | VARCHAR(50) | — |
| proration_amount_vnd | NUMERIC(12,2) | Partial billing khi upgrade giữa cycle |
| effective_date | DATE | Khi change áp dụng |
| changed_by | UUID FK | User triggered |
| reason | TEXT | — |
| created_at | TIMESTAMPTZ | — |

**Index:** `(subscription_id, created_at DESC)`, `(enterprise_id, change_type)`.

---

## Notes

- **#11 Phantom Files** — `provider_token_encrypted` BYTEA inline (AP-6), KHÔNG lưu file ngoài vì size nhỏ.
- **#9 Rounding Errors** — Mọi amount NUMERIC(14,2), KHÔNG FLOAT.
- **#19 Readable Passwords** — Token provider encrypt AES-GCM, KMS key management.
- **#4 Keyless Entry** — `payment_methods` trước khi delete, phải check không có pending `payment_transactions` (ON DELETE RESTRICT).
- **Audit:** Mọi thay đổi payment_methods ghi vào `audit.audit_logs` với `action_code = 'PAYMENT_METHOD_ADDED/REMOVED/SET_DEFAULT'`.

## Compliance
- PCI-DSS: KHÔNG lưu full card number plaintext (token only) — Phase 1 dùng provider-hosted checkout (Stripe Elements, VNPay redirect)
- Nghị định 123/2020 VN: e-invoice Phase 2 — tích hợp với tax API (Viettel, VNPT, Misa eInvoice)
