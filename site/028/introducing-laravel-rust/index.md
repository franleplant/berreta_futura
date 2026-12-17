# Introducing Laravel Rust

Berreta Futura · 2026-12-06 · ARTICLE · Taylor Otwell

[Article](https://berreta.franleplant.com/028/introducing-laravel-rust/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [Built for agents and the compiler](https://berreta.franleplant.com/028/introducing-laravel-rust/#section-built-for-agents-and-the-compiler)
- [Routes and input](https://berreta.franleplant.com/028/introducing-laravel-rust/#section-routes-and-input)
- [Data](https://berreta.franleplant.com/028/introducing-laravel-rust/#section-data)
- [Background work](https://berreta.franleplant.com/028/introducing-laravel-rust/#section-background-work)
- [Mail, realtime, and frontends](https://berreta.franleplant.com/028/introducing-laravel-rust/#section-mail-realtime-and-frontends)
- [Also included](https://berreta.franleplant.com/028/introducing-laravel-rust/#section-also-included)
- [Getting started](https://berreta.franleplant.com/028/introducing-laravel-rust/#section-getting-started)

Today we are releasing the first beta of Laravel Rust. It is not a blind port: it is Laravel reimagined in idiomatic Rust, with routing, middleware, sessions, authentication, models, queues, mail, workflows, and testing helpers. It is near feature parity with Laravel PHP, and the small gaps that remain will be closed within the coming weeks. We built it on the forward-looking perspective that humans will increasingly neither write nor manually read application code at scale. In that world, strong guardrails, strict compilers, and batteries-included conventions matter more than ever. In our internal benchmarks on Laravel Cloud, it runs 18x faster than Laravel PHP while using significantly less CPU and memory.

## Built for agents and the compiler

Every new application ships with agent skills that guide coding agents on how to write and test idiomatic Laravel Rust code.

The stack runs on Axum and Tokio and is asynchronous throughout: handlers, middleware, queries, the HTTP client, Redis, queues, S3, SQS, and WebSockets. Blocking work, such as bcrypt hashing and local disk I/O, is offloaded onto Tokio's blocking thread pool. When one request waits on a slow query or a long AI API call, the same threads keep serving thousands of others.

Column names, relationships, validated inputs, authorization checks, and secret values are verified at compile time.

## Routes and input

Routes live in `src/routes/web.rs` and `src/routes/api.rs`. With route model binding, `/users/42` loads user `42` or returns a `404`. Macros such as `route!(posts::show, &post)` are checked at compile time, so renaming a path never leaves broken string URLs behind.

Input is a struct marked `#[laravel::input]` with `#[validate(...)]` rules:

- Every input struct must declare who may submit it, or the code will not compile.
- Your handler runs only after validation passes. Browsers are redirected back with errors; API clients get a `422`.
- `..input` fills only declared columns, so extra client fields are ignored.
- `Sometimes<T>` separates omitted fields from explicit `null`. `Password` and `PasswordHash` keep plain-text passwords out of logs and hashes out of JSON.

## Data

Models are `#[model]` structs. Queries are checked by the compiler, combine with `&`, `|`, and `!`, and compile into parenthesized, parameterized SQL. Relationships are never silently lazy-loaded; you load them with `with`, preventing N+1 queries by design.

Migrations compile into the binary, so a deployed server can run `migrate` without your source files. The `db::query!` macro looks like string interpolation, but at compile time it turns every capture into a bound parameter, preventing SQL injection by construction.

## Background work

`laravel::task` provides `try_join!`, `select!`, `spawn_blocking`, and `background`. In-process ticks run on an interval and once more during graceful shutdown.

Jobs derive `Queueable` and are discovered automatically. A job holding a model serializes only its primary key and reloads a fresh record before `handle` runs. One API covers the database, Redis, SQS, and Laravel Cloud drivers.

Durable workflows are brand new in Laravel. A multi-day onboarding flow (send a welcome email, wait three days, send tips if no project exists yet) becomes one `async` function. Laravel executes each step once, saves its result, and suspends the run while it sleeps or waits on a webhook or approval link. A workflow waiting two weeks consumes no worker resources in the meantime, and it resumes cleanly across deployments and worker restarts. It runs on your existing queue workers, with no separate orchestration service.

## Mail, realtime, and frontends

Mailables are typed structs; Laravel renders HTML and plain-text versions automatically. Resend and SES transports, failover, and a local `log` mailer are included.

Adding `#[event(broadcast(..))]` sends an event's `pub` fields over WebSockets while keeping `pub(crate)` and private fields off the wire. A Reverb server written in Rust ships with the framework: run `laravel reverb:start` locally, then switch to managed Reverb on Laravel Cloud in production.

Inertia support covers React, Vue, and Svelte, including deferred props, live props, and server-side rendering. Server-rendered views are also built in.

## Also included

Automatic OpenTelemetry tracing, social login, feature flags, and head metadata. Every `#[laravel::test]` boots an isolated in-memory application, cache, and controllable clock.

## Getting started

Install the new Laravel CLI and create an application. Deploy the compiled binary on your own servers or on Laravel Cloud. The full documentation is at [laravel.com/rust/docs](https://laravel.com/rust/docs).

## Original sources

- [Introducing Laravel Rust](https://laravel.com/blog/introducing-laravel-for-rust) · 2026-12-01
