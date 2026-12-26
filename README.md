<div align="center">

<img src="https://raw.githubusercontent.com/marciopaiva/laravel-rust-infinispan/main/docs/assets/logo.svg" width="96" alt="">

# Laravel for Rust on Infinispan

**The [Laravel for Rust](https://laravel.com/rust) starter application, with its cache and sessions in [Infinispan](https://infinispan.org).**

[Run it](#run-it) · [Try it](#try-it) · [What changed](#what-changed) · [Tests](#tests) · [The package](https://github.com/marciopaiva/laravel-rust-infinispan)

</div>

This fork of [laravel/rust](https://github.com/laravel/rust) shows [laravel-rust-infinispan](https://crates.io/crates/laravel-rust-infinispan) in a real application: shared cache, locks, rate limiting and login sessions. It is a community project, not affiliated with or endorsed by Laravel.

## Run it

You need Rust 1.99 or newer and Docker or Podman.

**1. Get the code**

```shell
git clone -b infinispan https://github.com/marciopaiva/laravel-rust-infinispan-demo.git
cd laravel-rust-infinispan-demo
cp .env.example .env
```

**2. Start Infinispan and PostgreSQL**, which stores the users

```shell
docker run -d --name demo-infinispan -p 11222:11222 \
  -e USER=admin -e PASS=secret docker.io/infinispan/server:16.3
docker run -d --name demo-postgres -p 5432:5432 \
  -e POSTGRES_HOST_AUTH_METHOD=trust -e POSTGRES_DB=laravel docker.io/library/postgres:18-alpine

# Once Infinispan is up
for cache in laravel-cache laravel-sessions laravel-locks; do
  curl --digest -u admin:secret -H 'Content-Type: application/json' \
    -d '{"local-cache": {}}' "http://127.0.0.1:11222/rest/v2/caches/$cache"
done
```

**3. Select the drivers** in `.env`: change the first two lines, and add the others

```ini
SESSION_DRIVER=infinispan
CACHE_STORE=infinispan

INFINISPAN_SERVERS=127.0.0.1:11222
INFINISPAN_USERNAME=admin
INFINISPAN_PASSWORD=secret
INFINISPAN_INTELLIGENCE=basic
```

**4. Start the application**

```shell
cargo run -- key:generate
cargo run -- migrate
cargo run -- serve
```

## Try it

| Request | What it shows |
|---|---|
| `curl -b jar -c jar localhost:8000/demo/visits` | A counter shared by everyone, in the cache, and your own, in the session |
| `curl localhost:8000/demo/report` | A slow report, cached for a minute. A lock lets only one request build it. |
| `curl -i localhost:8000/demo/limited` | Rate limiting: the sixth request in a minute gets a 429 |

To see two servers share everything, start another one with `cargo run -- serve --port 8001` and repeat the first request on it with the same `jar`.

## What changed

| File | Change |
|---|---|
| [`Cargo.toml`](Cargo.toml) | The `laravel-rust-infinispan` dependency, and a Tokio feature for the demo report |
| [`src/app.rs`](src/app.rs) | Registers the provider |
| [`src/http/handlers/demo.rs`](src/http/handlers/demo.rs) | The demo endpoints, written only with Laravel's own APIs |
| [`src/routes/web.rs`](src/routes/web.rs) | Their routes |
| [`tests/infinispan.rs`](tests/infinispan.rs) | The functional tests |

[Compare with the original](https://github.com/laravel/rust/compare/0.x...marciopaiva:laravel-rust-infinispan-demo:infinispan).

## Tests

With both containers running:

```shell
cargo test
```

They cover the cache and session shared by two servers, expiry, the lock, the rate limit, and logging in and out.

## Clean up

```shell
docker rm -f -v demo-infinispan demo-postgres
```

## License

[MIT](LICENSE.md), like the original.
