# RustLab

AI-built experiments using the [official Laravel Rust starter](https://github.com/laravel/rust), pinned to 53c0ea15446e62fa719844c8b0a7426e72fc8baa. Experimental; not production-ready.

## Run locally

Install Rust 1.99+, Node 24 and PostgreSQL. Create a database named rust_lab, copy .env.example to .env, set DATABASE_URL and generate an application key following the [installation guide](https://laravel.com/rust/docs/installation).

```sh
cargo run -- migrate
npm ci
npm run dev
```

Open http://localhost:8000. Use synthetic data only; keep the application local.

## Experiments

- Inertia/React dashboard with light/dark mode
- Real JSON version, database query, cache and typed validation endpoints
- HTTP status, response and browser round-trip duration
- Session registration, login, logout and protected Inertia page
- Synthetic ORM CRUD round trip
- Authenticated, owner-scoped notes CRUD with relationships and pagination
- Temporary file storage round trip
- Event dispatch, synchronous job, background job and two-step durable workflow
- Image upload (validated, temporary, removed after the experiment)
- Scheduler heartbeat, log-only email and broadcast dispatch
- k6 smoke load test (benchmarks/smoke.js)
- Integration tests and GitHub Actions

## Verify

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run build
```

New experiments require a successful CI run. Pending: browser WebSocket subscription, notifications, full localization and Spatie integration. The workflow/queue buttons confirm dispatch, not completion. Keep the application local; demo registration and job dispatch are not intended for public deployment.

MIT license; see LICENSE.md.

## Infrastructure demos

Run `cargo run -- schedule:work` in a second terminal for the heartbeat. Use the database cache (not per-process memory) and the dev queue worker. The log mail transport never sends external email. Broadcasting defaults to the log driver; configure Reverb separately to test actual delivery. Run `k6 run benchmarks/smoke.js` against your own local server. No benchmark result is claimed until you run it.
