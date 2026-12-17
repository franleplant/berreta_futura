# How shaledb works

Berreta Futura · 2026-11-30 · ARTICLE · Dillon Mulroy

[Article](https://berreta.franleplant.com/026/how-shaledb-works/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Topology](https://berreta.franleplant.com/026/how-shaledb-works/#section-topology)
- [Layers](https://berreta.franleplant.com/026/how-shaledb-works/#section-layers)
- [Endpoints](https://berreta.franleplant.com/026/how-shaledb-works/#section-endpoints)
- [Writes and flush](https://berreta.franleplant.com/026/how-shaledb-works/#section-writes-and-flush)
- [Reads](https://berreta.franleplant.com/026/how-shaledb-works/#section-reads)
- [Background work](https://berreta.franleplant.com/026/how-shaledb-works/#section-background-work)
- [Compaction](https://berreta.franleplant.com/026/how-shaledb-works/#section-compaction)
- [Garbage collection](https://berreta.franleplant.com/026/how-shaledb-works/#section-garbage-collection)
- [Lifecycle and sharding](https://berreta.franleplant.com/026/how-shaledb-works/#section-lifecycle-and-sharding)

shaledb is a SlateDB-style log-structured merge tree on Cloudflare. Each database has one writer and many readers. Immutable SSTs live in R2, and each database's manifest is versioned with compare-and-swap, or CAS. The writer is a Durable Object whose SQLite table is both the write-ahead log and the memtable. A Cloudflare Workflow runs compaction. The system has 5 Workers, 4 Durable Object classes, 23 public endpoints, and 4 timers and crons.

## Topology

One Alchemy Stack deploys every part. Each database has its own writer and compactor Durable Object, and stores all of its data under `db/<id>/`.

## Layers

Each layer calls only the layers below it. `lsm-core` has no Cloudflare imports.

## Endpoints

`DbApiWorker`, `GcWorker`, and `ShardRouterWorker` serve the public routes under `/v1`. Internal APIs carry HTTP requests between Workers and Durable Objects.

## Writes and flush

A write is durable once SQLite commits it. A flush uploads the unflushed rows as one L0 SST, commits a new manifest by CAS, and only then marks the rows flushed. The rows stay in SQLite for transactions until a trim removes them.

```
flushLock
  flushOnce
    cut = memTable.meta.lastSeq
    ssts.write(keepReachableVersions(rows))
    exportChangelog                    # only with a changelog
    manifests.updateFrom(commitL0Flush)
      on WriterFencedError, markFenced
      on FlushedSeqStaleError, markFlushed and retry once
    memTable.markFlushed(cut), then trim
    refreshUnflushedCounters
    wakeCompactor if L0 has 4 SSTs     # in the background
```

## Reads

Reads run in the API Worker's isolate, not in the writer. The consistency level decides whether a read calls the writer. Block bytes come from two caches in front of R2.

## Background work

Nothing runs a polling loop. Every periodic process is a Durable Object alarm, a cron trigger, a Workflow, or `waitUntil`. An idle database has no alarm set.

## Compaction

The compactor plans jobs, and a Workflow runs them. The compactor records each job in its state before it launches the job. A job's commit replaces exactly its inputs and records its job id, so a retried commit changes nothing.

## Garbage collection

Each database's compactor runs that database's garbage collection, one collection at a time. A cron sweep, `sweepPage(50)` every five minutes, handles what no compactor handles: removed databases, lost wakes, and holds that forks keep on their sources.

## Lifecycle and sharding

Every lifecycle change is a manifest CAS. A fork copies no data. It references the source's SSTs and holds the source until the fork's compactions have rewritten them.

## Original sources

- [How shaledb works](https://shaledb.mulroy.workers.dev)
