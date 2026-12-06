---
source_ids:
- aws-is-rewriting-the-database-stack-re-invent-20-8e513288
content_mode: article
label: ARTICLE
---

For decades, we've built databases for applications and humans. Now we're building them for AI agents, and that changes almost everything. At re:Invent 2026, AWS announced branching for PostgreSQL, native multi-tenancy, continuous replication to Iceberg, distributed DuckDB, and a new approach to data security. Together, they show we're moving away from databases as static infrastructure and toward databases as programmable environments. The missing piece is a workflow that connects them: inspect, branch, verify, monitor.

## Branching

AWS introduced native database branching for Aurora PostgreSQL. Every developer, AI agent, and pull request can now have its own isolated copy of production: copy-on-write storage, serverless compute that scales to zero, automatic expiration, and inherited permissions and masking policies. You pay for compute and modified data. An agent can create an index, benchmark it, and delete the branch without touching production.

Neon and Xata helped popularize branching. AWS entering the space is another strong signal that it's becoming fundamental infrastructure. My prediction: within the next few years, creating a database branch will feel as natural as creating a Git branch.

Status: preview, Aurora PostgreSQL 17+.

## Multi-tenancy

Aurora Data Groups are a new approach to organizing tenant data inside shared infrastructure. Each tenant can have its own encryption key, independent backup and recovery, and the ability to move to another cluster. If one of 1,000 customers on a shared cluster takes a significant portion of the workload, you could move its data group to a dedicated cluster instead of building a migration pipeline. AWS claims this can happen in seconds.

Multi-tenancy is moving from the application layer into the database infrastructure.

Status: preview.

## PostgreSQL to Iceberg

Not every query belongs in production, especially when agents run dozens of exploratory queries to answer one question. AWS introduced continuous, managed replication from Aurora PostgreSQL to S3 Tables in Apache Iceberg, including supported schema changes. You choose what to replicate, and analytical engines can access it within minutes. Athena, Redshift, EMR, or another compatible Iceberg engine can read the same data.

PostgreSQL for transactions, Iceberg for analytical storage, and your compute engine chosen separately.

Status: preview.

## DuckDB in Athena

Athena is now powered by DuckDB. According to AWS: up to 2x faster queries, up to 50% lower query costs on large datasets, distributed execution, Iceberg v3, Arrow streaming, and an open-source DuckDB extension for Athena. You can develop SQL locally and run it at cloud scale. AWS also plans to bring DuckDB into EMR and Redshift.

The numbers are AWS benchmarks, not independent results. The architectural direction is more interesting than the benchmarks.

Status: public preview.

## Data Grants

Giving agents database access is easy. Giving them the right access is considerably harder. Data Grants associate access policies with the data itself, with storage-level authorization and fine-grained enforcement by trusted query engines. An agent could analyze customer revenue without reading email addresses. PostgreSQL already has similar primitives, such as column-level `GRANT`; AWS wants comparable concepts across multiple analytical systems.

Security should not depend on an AI agent remembering what it is allowed to do.

Status: in development. AWS plans to open-source the policy language in early 2027.

## AWS Context

Give an agent `gross_revenue`, `net_revenue`, `recognized_revenue`, `recurring_revenue`, and `projected_revenue`, then ask for last month's revenue. It can understand SQL perfectly and still return the wrong answer. AWS Context tries to solve this by connecting data sources, metadata, relationships, and business definitions into a context graph agents can query. Creation and storage are free across supported services, including Aurora, RDS, DynamoDB, Athena, Redshift, and S3 Tables.

A syntactically correct query can still produce a completely wrong answer.

Status: generally available.

## System Tables

AWS expanded System Tables to 20 services, exposing more than 100 tables of infrastructure metadata and usage in Iceberg format. Developers and agents can query the cloud the way PostgreSQL developers query system catalogs, instead of navigating dozens of dashboards.

## What's still missing

A branch doesn't guarantee a safe migration. Read-only access doesn't guarantee efficient queries. Generated SQL doesn't guarantee a correct result. The next challenge is connecting these capabilities into one workflow: inspect, branch, verify, monitor. That's a big part of why I'm building PGBot.
