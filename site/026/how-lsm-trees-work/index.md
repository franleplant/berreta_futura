# How LSM trees work

Berreta Futura · 2026-11-30 · ARTICLE · Dillon Mulroy

[Article](https://berreta.franleplant.com/026/how-lsm-trees-work/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Writes](https://berreta.franleplant.com/026/how-lsm-trees-work/#section-writes)
- [SSTables](https://berreta.franleplant.com/026/how-lsm-trees-work/#section-sstables)
- [Reads](https://berreta.franleplant.com/026/how-lsm-trees-work/#section-reads)
- [Compaction](https://berreta.franleplant.com/026/how-lsm-trees-work/#section-compaction)

An LSM tree never updates data in place. It buffers writes in memory, writes them to disk as sorted, immutable files, and merges those files later in the background. A read searches from newest to oldest and stops at the first match. RocksDB, LevelDB, Cassandra, ScyllaDB, and HBase store their data this way.

## Writes

A B-tree updates sorted pages in place. Each write costs a random seek, and the disk rewrites the whole page even when only a few bytes change. An LSM tree batches writes and appends them, because disks and SSDs write sequential data faster than scattered updates.

Every `put` appends the change to the **write-ahead log**, so a crash loses nothing. It then inserts the change into the **memtable**, a sorted in-memory structure, usually a skip list. An update is a newer entry for the same key. A delete writes a marker called a **tombstone**.

When the memtable is full, the engine freezes it and starts a new one. A background thread writes the frozen memtable to level 0 as an SSTable, in one sequential pass. The engine then deletes the log segment that the flush covered.

## SSTables

An SSTable is an immutable file of key-value pairs sorted by key. It never changes, so readers need no locks.

- **Data blocks:** 4 to 64 KiB of sorted entries, often prefix-compressed and checksummed. A read loads one block, not the whole file.
- **Filter block:** a bloom filter over every key in the file.
- **Index block:** each data block's last key and byte offset. Binary search picks the right block.
- **Footer:** a fixed-size trailer that points to the index and filter blocks. A reader opens the file by reading it.

A bloom filter is a bit array. Adding a key sets *k* bits chosen by *k* hash functions. If any of those bits is 0 when checking, the key was never added. If all are 1, the key might be present. It never gives a false negative. At 10 bits per key, it gives a false positive for about 1% of missing keys, and a filter that size fits in memory.

## Reads

One key can have versions in the memtable, in several L0 files, and in deeper levels at once. Newer data is always in a higher level, so a read checks from top to bottom and returns the first version it finds. If that version is a tombstone, the answer is "not found."

- **Memtable, then immutable memtables:** in memory, no disk read.
- **Every L0 file, newest first:** L0 files are raw flushes, and their key ranges overlap.
- **One file per deeper level:** from L1 down, files in a level never overlap.
- **Inside each candidate:** key range, then bloom filter, then index, then one data block.

A lookup for a missing key checks every level, but most of those checks are filter lookups in memory. Range scans can't use bloom filters. A scan merges one iterator per sorted run, so each extra file adds an iterator to every scan.

## Compaction

Without compaction, every flush adds a file and nothing removes one. Compaction merges a set of already-sorted SSTables in one pass, writes new ones, and keeps only the newest version of each key.

It can't drop a tombstone right away. If it did while an older `cat:v1` still existed below, reads would return the deleted value again. A tombstone is dropped only at a level with nothing older beneath it: the record of a deletion must outlive what it deletes.

Compaction shares disk bandwidth with user requests. If writes arrive faster than it merges them, L0 grows, reads slow down, and engines stall writes until compaction catches up.

Every strategy trades three costs: bytes written per byte the user writes, places checked per lookup, and disk used per byte of live data. No strategy minimizes all three.

| Cost | Leveled (RocksDB, LevelDB default) | Tiered (Cassandra STCS, RocksDB universal) |
| --- | --- | --- |
| Write amplification | Higher, about 10 times per level | Lower, about once per tier |
| Read amplification | Low, one file per level | Higher, every overlapping run |
| Space amplification | Low, about 10% stale data | Higher, up to double during large merges |
| Good fit | Read-heavy, space-sensitive | Write-heavy, time series |

In leveled compaction, each level is one sorted run about 10 times larger than the one above. When a level is over its limit, one of its files merges into the files it overlaps in the next level. In tiered compaction, each tier holds several overlapping runs of similar size. When a tier has enough runs, they merge into one larger run in the next tier.

## Original sources

- [How LSM trees work](https://lsmtrees.fyi/)
