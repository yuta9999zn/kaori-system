---
code: ENT-CUSTOMER
title: "Thực thể dữ liệu: Khách hàng và đối tác"
doc_type: entity
version: 0.1.0
status: in_review
updated: 2026-11-22
source: docs/source/templates/ent.md + docs/source/data/modules/CUSTOMER.json
hash: sha256:93041d74ebe78e7832435bce4fe08c90755c328a5003468e97c6c9a66ea02ff3
---

# Thực thể dữ liệu: Khách hàng và đối tác

| Mục | Nội dung |
|---|---|
| Phân hệ | Khách hàng và đối tác (CUSTOMER) |
| Tài liệu liên quan | [DOMAIN](DOMAIN.md) · [FDD-CUSTOMER](FDD-CUSTOMER.md) · [MIG](MIG.md) |

Bảng và cột đọc từ ảnh chụp schema `infrastructure/postgres/schema_snapshot.txt`, tệp mà CI giữ khớp với các migration. Bảng có RLS thì mỗi tenant chỉ thấy dòng của mình (K-1).

## Tổng quan

| Bảng | Số cột | RLS | Khoá chính | Tham chiếu tới |
|---|---|---|---|---|
| `customers` | 28 | Có | customer_id | `enterprises` |
| `vendors` | 28 | Có | vendor_id | `enterprises` |
| `customer_contracts` | 23 | Có | contract_id | `customers`, `enterprises` |
| `vendor_contracts` | 23 | Có | contract_id | `enterprises`, `vendors` |
```mermaid
erDiagram
    customers ||--o{ customer_contracts : ""
    enterprises ||--o{ customer_contracts : ""
    enterprises ||--o{ customers : ""
    enterprises ||--o{ vendor_contracts : ""
    vendors ||--o{ vendor_contracts : ""
    enterprises ||--o{ vendors : ""
```
## Chi tiết từng bảng

### customers

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `customer_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `code` | character varying(50) | Không | — |  |
| `customer_name` | text | Không | — |  |
| `contact_person` | text | Có | — |  |
| `phone` | character varying(50) | Có | — |  |
| `email` | character varying(254) | Có | — |  |
| `tax_code` | character varying(50) | Có | — |  |
| `id_card_number` | character varying(50) | Có | — |  |
| `address` | text | Có | — |  |
| `city` | text | Có | — |  |
| `country` | character varying(10) | Không | `'VN'::character varying` |  |
| `customer_type` | character varying(20) | Không | — |  |
| `industry` | text | Có | — |  |
| `years_in_business` | integer | Có | — |  |
| `employees_count` | integer | Có | — |  |
| `annual_revenue_vnd` | numeric(20,0) | Có | — |  |
| `credit_rating` | character varying(10) | Có | — |  |
| `titles_awards` | text | Có | — |  |
| `certifications` | text | Có | — |  |
| `experience_summary` | text | Có | — |  |
| `relationship_tier` | character varying(20) | Có | — |  |
| `first_contact_date` | date | Có | — |  |
| `assigned_account_manager` | character varying(254) | Có | — |  |
| `note` | text | Có | — |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### vendors

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `vendor_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `code` | character varying(50) | Không | — |  |
| `vendor_name` | text | Không | — |  |
| `contact_person` | text | Có | — |  |
| `phone` | character varying(50) | Có | — |  |
| `email` | character varying(254) | Có | — |  |
| `tax_code` | character varying(50) | Có | — |  |
| `address` | text | Có | — |  |
| `city` | text | Có | — |  |
| `country` | character varying(10) | Không | `'VN'::character varying` |  |
| `vendor_type` | character varying(20) | Không | — |  |
| `services_offered` | text | Có | — |  |
| `industries_served` | text | Có | — |  |
| `years_in_business` | integer | Có | — |  |
| `employees_count` | integer | Có | — |  |
| `annual_revenue_vnd` | numeric(20,0) | Có | — |  |
| `credit_rating` | character varying(10) | Có | — |  |
| `certifications` | text | Có | — |  |
| `titles_awards` | text | Có | — |  |
| `experience_summary` | text | Có | — |  |
| `reliability_tier` | character varying(20) | Có | — |  |
| `first_contract_date` | date | Có | — |  |
| `managed_by` | character varying(254) | Có | — |  |
| `note` | text | Có | — |  |
| `status` | character varying(20) | Không | `'active'::character varying` |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### customer_contracts

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `contract_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `customer_id` | uuid | Không | — | → `customers` |
| `contract_no` | character varying(100) | Không | — |  |
| `contract_type` | character varying(40) | Không | — |  |
| `description` | text | Có | — |  |
| `signed_at` | date | Có | — |  |
| `start_at` | date | Có | — |  |
| `end_at` | date | Có | — |  |
| `value_vnd` | numeric(20,0) | Có | — |  |
| `currency` | character varying(10) | Không | `'VND'::character varying` |  |
| `payment_terms_days` | integer | Có | — |  |
| `payment_schedule` | character varying(40) | Có | — |  |
| `status` | character varying(20) | Không | `'draft'::character varying` |  |
| `signed_by_customer` | text | Có | — |  |
| `customer_signer_title` | text | Có | — |  |
| `signed_by_us` | text | Có | — |  |
| `us_signer_title` | text | Có | — |  |
| `attachment_uri` | text | Có | — |  |
| `renewal_type` | character varying(20) | Có | — |  |
| `note` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |

### vendor_contracts

| Cột | Kiểu | Cho phép rỗng | Mặc định | Tham chiếu |
|---|---|---|---|---|
| `contract_id` (PK) | uuid | Không | `gen_random_uuid()` |  |
| `enterprise_id` | uuid | Không | — | → `enterprises` |
| `vendor_id` | uuid | Không | — | → `vendors` |
| `contract_no` | character varying(100) | Không | — |  |
| `contract_type` | character varying(40) | Không | — |  |
| `description` | text | Có | — |  |
| `signed_at` | date | Có | — |  |
| `start_at` | date | Có | — |  |
| `end_at` | date | Có | — |  |
| `value_vnd` | numeric(20,0) | Có | — |  |
| `currency` | character varying(10) | Không | `'VND'::character varying` |  |
| `payment_terms_days` | integer | Có | — |  |
| `payment_schedule` | character varying(40) | Có | — |  |
| `status` | character varying(20) | Không | `'draft'::character varying` |  |
| `signed_by_vendor` | text | Có | — |  |
| `vendor_signer_title` | text | Có | — |  |
| `signed_by_us` | text | Có | — |  |
| `us_signer_title` | text | Có | — |  |
| `attachment_uri` | text | Có | — |  |
| `renewal_type` | character varying(20) | Có | — |  |
| `note` | text | Có | — |  |
| `created_at` | timestamp with time zone | Không | `now()` |  |
| `updated_at` | timestamp with time zone | Không | `now()` |  |
