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
- Integration tests

## Verify

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run build
```

Compilation and tests are unverified. Planned: authentication, CRUD, relations, queues, workflows, broadcasting, uploads, notifications, localization and load testing.

MIT license; see LICENSE.md.
