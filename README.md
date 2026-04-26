# Kaori — NB/RJ Data Pipeline

> **Note (2026-04-26):** This repo is now the home of the **Kaori AI SaaS platform** (B2B AI-driven business intelligence). The legacy NB/RJ ETL pipeline documented below still ships as part of the platform's data ingestion layer — see CLAUDE.md §3 ("Legacy scripts, kept, reused by pipeline").
>
> For the SaaS platform:
> - **`CLAUDE.md`** — living architecture doc (tech stack · invariants · phase status)
> - **`docs/README.md`** — navigation index for all docs
> - **`docs/PHASE1_CLOSEOUT_PLAN.md`** — active execution tracker
>
> The sections below describe the legacy ETL component only.

---

Internal data infrastructure for Natural Beauty Japan and RJ Group.

## What this does

1. Reads existing Excel files → loads into PostgreSQL
2. Classifies LPBank bank statements automatically
3. Maintains NB customer master database
4. Sends daily morning report to Zalo group

## Quick start

```bash
# 1. Install dependencies
pip install -r requirements.txt

# 2. Set up environment
cp .env.example .env
# Edit .env with your DB credentials and file paths

# 3. Create database tables
psql -U kaori_user -d kaori -f sql/schema.sql

# 4. Load existing data (first time — loads all historical files)
python etl/load_all.py

# 5. Classify bank statements
python etl/classify_bank.py path/to/lpbank_export.csv

# 6. Send morning report manually (to test)
python reports/morning_report.py --dry-run

# 7. Schedule morning report (Windows Task Scheduler)
# Run: python reports/morning_report.py
# Schedule: daily at 07:30
```

## File structure

```
sql/schema.sql          - Database tables
etl/load_all.py         - Runs all ETL loaders
etl/load_daily_revenue.py
etl/load_monthly_pnl.py
etl/load_nb_customers.py
etl/load_staff_shifts.py
etl/load_rj_revenue.py
etl/classify_bank.py
config/bank_rules.json  - Bank classification rules (edit this, not the code)
reports/morning_report.py
utils/db.py             - Database connection
utils/logger.py         - ETL run logging
```

## Adding a new bank rule

Edit `config/bank_rules.json`. No code changes needed.

```json
{
  "CUSTOMER_PAYMENT": ["NATURAL BEAUTY", "NB ", "THANH TOAN DICH VU"],
  "PAYROLL": ["LUONG", "TIEN LUONG", "SALARY"],
  ...
}
```

## Dashboard

Connect Looker Studio to PostgreSQL:
- Host: your DB host
- Port: 5432
- Database: kaori
- Use read-only user: `kaori_readonly`

Views to use in Looker Studio:
- `v_daily_revenue_summary`
- `v_nb_customer_stats`
- `v_bank_monthly_summary`
