# The Database Pin: Zero-Downtime Database Migrations with Strong Read-After-Write Consistency

Berreta Futura · 2026-11-30 · ARTICLE · Krithika R.

[Article](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Why the standard techniques fell short](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/#section-why-the-standard-techniques-fell-short)
- [The pin](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/#section-the-pin)
- [The routing rules](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/#section-the-routing-rules)
- [Migrating and rolling back](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/#section-migrating-and-rolling-back)
- [When the pin store fails](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/#section-when-the-pin-store-fails)
- [Where it fits](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/#section-where-it-fits)

LinkedIn's Business Platform runs the payments, quoting, billing, contracts, and ordering behind every transaction on LinkedIn. We had to move it from Oracle to MySQL while customers were using it, with zero data loss, full transactional correctness, and no downtime. Existing playbooks required a maintenance window, risked stale or conflicting data, or added complexity that didn't scale. So we built the Database Pin: a small, self-expiring record saying an entity's source of truth is, for now, a particular database. While the pin lives, it overrides the migration feature flag and refreshes on every write; when writes stop, it expires and the entity follows the ramp. It shows that strong consistency during a live migration doesn't require downtime, distributed transactions, or complex coordination, and it isn't specific to Oracle and MySQL.

## Why the standard techniques fell short

In financial systems, a few minutes of blocked writes or one stale balance can charge a customer twice or strand an order.

- **Dual writes:** No atomic transaction spans two databases, so a partial failure leaves them silently diverging. Outbox, sagas, 2PC, and reconciliation each add latency, cover one side, or catch divergence afterward.
- **CDC replication with shadow reads:** Lag, seconds normally and minutes under load, lets a read miss a recent write. Pausing traffic to wait means downtime that scales with the lag.
- **Distributed locks per key:** Under financial write concurrency, lock timeouts start looking like outages.
- **Write blocking per cohort:** Still downtime, just scoped smaller.
- **Dual reads with conflict resolution:** Rules like last-write-wins can silently pick the wrong side, catch problems only after a read has seen them, and double read latency.

Each is proven. None was built for zero downtime, zero loss, and read-after-write consistency together, under live traffic, across data centers.

## The pin

LinkedIn's Entity Routing Service (ERS) keeps an entity's traffic in one data center and, during failover, holds a recently written entity in place until its replication catches up. The Database Pin extends that decade-old pattern from failover to database migration. ERS isn't a prerequisite: multi-data center setups need some sticky routing, and a single data center needs none.

A pin is a key-value record:

- **Key:** `{migration_id}::{entity_urn}`
- **Value:** which database owns the entity, plus audit metadata.
- **TTL:** refreshed on every write; set dynamically from live replication-lag metrics, or statically to the lag SLO or the observed upper bound.

It needs a low-latency, persistent store. One with native TTL, like the Couchbase we use, lets expired pins disappear on their own. Because ERS already holds traffic in one data center, we scope pins to one data center; replicate them only if your sticky routing doesn't handle failover itself.

The application asks a routing library which database to use. The library checks the pin store, then falls back to a 0–100% migration feature flag. The two databases replicate bidirectionally.

## The routing rules

- **Precedence and self-healing:** An unexpired pin beats the flag. When writes stop and the TTL lapses, the entity falls back to the ramp.
- **Strict or lenient:** Strict mode persists the pin before the database write and rejects the write if the pin store fails. Lenient mode attempts the pin with or after the write, preferring availability.

## Migrating and rolling back

We bootstrap the target from a snapshot with bidirectional replication, bring the pin library and store online, validate with shadow reads and with shadow or test-customer writes, then ramp the flag in small steps. At each step we watch application metrics, replication lag, latency, pin store fallback rate, and shadow-read mismatches, pausing or rolling back on any spike.

The migration ends when the flag is at 100% and no pin anywhere still references the source. Once the last such pin expires, the migration is, by definition, complete.

To roll back, we ramp the flag down. Unpinned entities return to the old database at once. Pinned ones stay on the new database until their pins expire, since moving them mid-write would be the risky move.

## When the pin store fails

The library can fail closed and block traffic, or fail open and treat a lookup failure as "no pin found." We fail open, since most of our traffic is reads and our Couchbase cluster is highly available. The risk is a stale read for a just-migrated entity, not a lost or corrupted write, and it's rare and self-healing.

## Where it fits

- A stable, routable identifier per entity; for us, the customer identifier.
- Every request for an entity reaching the same pin state, through a globally consistent pin store or sticky routing to a home data center. Otherwise data centers could briefly disagree about a pin, a conflict this mechanism isn't designed to resolve on its own.
- Tolerance for a pin write before every write and a new TTL-native store. With Couchbase, the added latency had a p90 of 10 ms or less.
- A boundable replication-lag SLO to calibrate the TTL against. With highly variable or unbounded lag, that calibration is much harder.

Migrations that can tolerate downtime, or lack per-record granularity requirements, may be simpler to run with an established approach. We'd encourage teams with similar sticky-routing infrastructure to consider the pin before reaching for dual writes or a maintenance window.

Figure · [Figure 2: Entity Routing Service keeps sticky routing consistent during normal operation and holds back entities individually during failover until their replication has caught up.](https://berreta.franleplant.com/026/the-database-pin-zero-downtime-database-migratio/#figure-figure-2)

## Original sources

- [The Database Pin: Zero-Downtime Database Migrations with Strong Read-After-Write Consistency](https://www.linkedin.com/blog/engineering/infrastructure/the-database-pin-zero-downtime-database-migrations-with-strong-read-after-write-consistency) · 2026-11-26
