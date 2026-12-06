# AWS Is Rewriting the Database Stack: re:Invent 2026

By alex shapalov

For decades, we've been building databases for applications and humans.

Now we're building them for AI agents.

And that changes almost everything.

At re:Invent 2026, AWS announced database branching for PostgreSQL, native multi-tenancy, continuous replication to Iceberg, distributed DuckDB, and a new approach to data security.

Individually, these are interesting features. Together, they tell a much bigger story.

Here are seven announcements every database developer should pay attention to.

## 1. Database branching is becoming an industry standard

![](media/001.jpg)

Git branches changed how we develop software. Database branches could do the same for data.

AWS introduced native database branching for Aurora PostgreSQL.

Every developer, AI agent, and pull request can now have its own isolated copy of a production database.

Under the hood:

- Copy-on-write storage.
- Independent serverless compute.
- Scale to zero.
- Automatic branch expiration.
- Inherited permissions and data masking policies.
- Pay for compute and modified data.

Imagine an AI agent experimenting with a new index:

```sql
CREATE INDEX idx_orders_customer
ON orders (customer_id, created_at DESC);

EXPLAIN (ANALYZE, BUFFERS)
SELECT *
FROM orders
WHERE customer_id = 42
ORDER BY created_at DESC
LIMIT 100;
```

Run it. Benchmark it. Delete the branch.

No production changes. No shared staging database. No fighting with other developers over test environments.

Companies like Neon and Xata helped popularize database branching. AWS entering this space is another strong signal that branching is becoming fundamental infrastructure.

**My prediction: within the next few years, creating a database branch will feel as natural as creating a Git branch.**

Status: Preview, Aurora PostgreSQL 17+.

[Official AWS announcement](https://aws.amazon.com/about-aws/whats-new/2026/12/aurora-postgresql-branching-preview/)

## 2. Multi-tenancy finally becomes a database primitive

![](media/002.jpg)

If you've ever built a multi-tenant SaaS application, you know the pain.

Shared tables? Separate schemas? Separate databases? Dedicated clusters?

Every approach comes with trade-offs.

AWS introduced Aurora Data Groups — a new approach to organizing tenant data inside shared database infrastructure.

Each tenant can have:

- Its own encryption key.
- Independent backup and recovery.
- The ability to move to another cluster.
- Shared infrastructure with other tenants.

Imagine having 1,000 customers on a shared PostgreSQL cluster.

One customer suddenly becomes responsible for a significant portion of the workload. Instead of building an entire migration pipeline, you could move that customer's data group to a dedicated cluster.

AWS claims this movement can happen in seconds.

This is particularly interesting for SaaS companies, where tenant isolation and resource management are architectural problems that developers have traditionally solved themselves.

**Multi-tenancy is moving from the application layer into the database infrastructure.**

Status: Preview.

[Official AWS announcement](https://aws.amazon.com/about-aws/whats-new/2026/12/amazon-aurora-data-groups/)

## 3. PostgreSQL meets Apache Iceberg

![](media/003.jpg)

Not every query belongs in your production database.

Especially when AI agents start executing dozens of exploratory queries to answer a single question.

AWS introduced continuous, managed replication from Aurora PostgreSQL to Amazon S3 Tables using Apache Iceberg.

The architecture is simple:

PostgreSQL → S3 / Iceberg → Analytical engines

AWS handles replication, including supported schema changes. Developers can select which data to replicate, and analytical engines can access it within minutes.

Imagine running this query across years of historical data:

```sql
SELECT
    date_trunc('month', created_at) AS month,
    COUNT(*) AS orders,
    SUM(total_amount) AS revenue
FROM orders
GROUP BY 1
ORDER BY 1 DESC;
```

Instead of scanning millions of rows in your transactional PostgreSQL database, execute it against your analytical storage.

Athena, Redshift, EMR, or another compatible Iceberg engine can consume the same data.

**PostgreSQL for transactions. Iceberg for analytical storage. Choose your compute engine separately.**

Less custom infrastructure. More interoperability.

Status: Preview.

[Official AWS announcement](https://aws.amazon.com/about-aws/whats-new/2026/12/aurora-postgresql-s3-tables-preview/)

## 4. DuckDB is becoming a cloud-scale engine

![](media/004.jpg)

This might be my favorite analytics announcement.

Amazon Athena is now powered by DuckDB in public preview.

Think about that.

An analytical database that became popular for running SQL directly on your laptop is now powering a distributed AWS analytics service.

According to AWS:

- Up to 2x faster queries.
- Up to 50% lower query costs on large datasets.
- Distributed query execution.
- Apache Iceberg v3 support.
- Apache Arrow streaming.
- An open-source DuckDB extension for Athena.

You can develop analytical SQL locally:

```sql
SELECT
    customer_id,
    SUM(amount) AS revenue
FROM read_parquet('orders/*.parquet')
GROUP BY customer_id
ORDER BY revenue DESC
LIMIT 10;
```

Then use Athena to execute analytical workloads at cloud scale.

AWS also plans to bring DuckDB into EMR and Redshift.

The performance numbers are AWS benchmarks, not independent results. But the architectural direction is more interesting than the benchmarks.

**DuckDB is no longer just an embedded analytical database. Its SQL ecosystem is becoming a foundation for cloud analytics.**

Local development. Distributed execution. Open data formats.

That's a powerful combination.

Status: Public preview.

[Official AWS announcement](https://aws.amazon.com/about-aws/whats-new/2026/12/amazon-athena-now-powered-by-duckdb/)

[DuckDB's re:Invent coverage](https://duckdb.org/library/aws-reinvent-2026-data-and-ai-keynote/)

## 5. Security needs to follow the data

![](media/005.jpg)

Giving AI agents access to databases is easy.

Giving them the right access is considerably harder.

AWS presented a new concept called Data Grants.

The idea is to associate access policies with the data itself, with storage-level authorization and fine-grained enforcement by trusted query engines.

Imagine an agent that can analyze customer revenue but cannot read customer email addresses or other sensitive information.

PostgreSQL developers already have similar primitives:

```sql
CREATE ROLE analytics_agent LOGIN;

GRANT USAGE ON SCHEMA public
TO analytics_agent;

GRANT SELECT (customer_id, revenue)
ON customers TO analytics_agent;
```

Assuming the role has no broader inherited permissions, it can access the specified columns without reading the entire table.

AWS wants to bring comparable concepts to data accessed across multiple analytical systems.

This matters because data is increasingly consumed by different engines, applications, and autonomous agents.

**Security should not depend on an AI agent remembering what it is allowed to do. Infrastructure should enforce it.**

Status: In development. AWS plans to open-source the policy language in early 2027.

[AWS Data & AI Keynote — Data Grants](https://www.youtube.com/watch?v=z8R2Bu9C7y8&t=2846s)

## 6. AI agents need context, not just SQL access

![](media/006.jpg)

Imagine giving an AI agent access to a database containing these columns:

- gross_revenue
- net_revenue
- recognized_revenue
- recurring_revenue
- projected_revenue

Then ask it:

"What was our revenue last month?"

Which column should it use?

The agent can understand SQL perfectly and still return the wrong answer.

This is the problem AWS Context is trying to solve.

It connects data sources, metadata, relationships, and business definitions into a context graph that agents can query.

AWS is making context graph creation and storage free across supported database and analytics services, including Aurora, RDS, DynamoDB, Athena, Redshift, and S3 Tables.

I think this is an important direction.

Database intelligence is not just about generating SQL. It's about understanding what the data actually means.

**A syntactically correct query can still produce a completely wrong answer.**

Status: Generally available.

[More about AWS Context](https://aws.amazon.com/data/context/)

## 7. Your entire infrastructure becomes queryable

PostgreSQL developers love system catalogs.

We can inspect active connections, analyze query execution, discover indexes, and investigate database behavior using SQL.

```sql
SELECT
    query,
    calls,
    total_exec_time
FROM pg_stat_statements
ORDER BY total_exec_time DESC
LIMIT 10;
```

Now imagine applying a similar concept across cloud infrastructure.

AWS expanded its System Tables to cover 20 AWS services, exposing more than 100 tables of infrastructure metadata and usage information in Apache Iceberg format.

The possibilities are interesting:

- Infrastructure diagnostics.
- Automated cost optimization.
- Resource discovery.
- Usage analysis.
- AI-powered infrastructure troubleshooting.

Instead of navigating dozens of dashboards, developers and agents can query infrastructure information directly.

**SQL remains one of the most powerful interfaces we have. Even in the AI era.**

[Official AWS announcement](https://aws.amazon.com/about-aws/whats-new/2026/11/aws-expands-system-tables-20-services/)

## The bigger picture

Look at these announcements together.

![](media/007.jpg)

- Databases become branchable.
- Tenant data becomes more portable.
- Analytical storage becomes more open.
- Query engines become interchangeable for supported workloads.
- Security becomes more data-centric.
- Agents gain business context.
- Infrastructure becomes queryable.

We're moving away from databases as static infrastructure and toward databases as programmable environments.

But there's still a missing piece.

Creating a database branch doesn't guarantee that a migration is safe.

Giving an agent read-only access doesn't guarantee that its queries are efficient.

Generating SQL doesn't guarantee that the result is correct.

The next challenge is connecting all these capabilities into a complete developer workflow:

**Inspect → Branch → Verify → Monitor.**

Understand the database.

Experiment in isolation.

Verify changes before deployment.

Observe their impact in production.

That's the direction I believe database tooling is heading.

And it's a big part of why I'm building PGBot.

The future of databases isn't just about storing data or executing queries faster.

**It's about giving developers and AI agents the freedom to move fast without breaking production.**

And we're just getting started.

Sources:

[AWS re:Invent 2026 — Data & AI Keynote](https://www.youtube.com/watch?v=z8R2Bu9C7y8)

[AWS News Blog — AWS helps agents do more with your data](https://aws.amazon.com/blogs/aws/aws-helps-agents-do-more-with-your-data/)

[PGBot on GitHub](https://github.com/topics/pgbot)
