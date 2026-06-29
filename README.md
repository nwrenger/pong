# Pong

Pong is a small self-hosted network monitoring dashboard. It runs a Rust server that periodically pings a target host, stores the results as daily log files, exposes the data through a JSON API, and serves a static Svelte dashboard for browsing latency, packet loss, and basic host system metrics.

## Features

- Periodic ICMP ping checks against a configurable target, defaulting to `1.1.1.1`.
- Daily append-only log files in `logs/`, with automatic cleanup for files older than eight weeks.
- API endpoints for recent ping samples and current system status.
- Static Svelte frontend with range presets, latency chart, packet-loss highlighting, and min/avg/max summaries.
- Host system overview for load, memory usage, and temperature.
- Generated TypeScript API client via `gluer`.

## Tech Stack

- Rust 2024 with Axum, Tokio, Tower, sysinfo, tracing, and clap.
- SvelteKit, Svelte 5, Vite, Tailwind CSS, Skeleton, and Unovis.
- Bun for frontend dependency management.

## Requirements

- Rust toolchain with Cargo.
- Bun for the frontend.
- A working system `ping` command.

## Project Layout

```text
.
├── src/                 # Rust backend
│   ├── main.rs          # CLI parsing, validation, task startup
│   ├── ping/            # Ping execution, parsing, log rotation, log reads
│   ├── server/          # Axum server, API routes, static file serving
│   └── hardware.rs      # System status collection
├── view/                # SvelteKit frontend
│   └── src/lib/api.ts   # Generated API client, ignored by git
└── logs/                # Runtime ping logs, ignored by git
```

## Development

Install frontend dependencies:

```sh
cd view
bun install
```

Run the backend from the repository root:

```sh
cargo run -- 127.0.0.1:8080
```

Run the frontend dev server in another terminal:

```sh
cd view
bun run dev
```

The Vite dev server proxies `/api` to `http://127.0.0.1:8080`.

## Production Build

Generate or refresh the TypeScript API client by compiling the Rust project:

```sh
cargo check
```

Build the static frontend:

```sh
cd view
bun run build
```

Serve the generated frontend with the Rust server:

```sh
cargo run --release -- 0.0.0.0:8080 -v view/build
```

## CLI

```text
pong [OPTIONS] <HOST>
```

Arguments and options:

- `<HOST>`: bind address for the server, for example `127.0.0.1:8080` or `0.0.0.0:8080`.
- `-v <VIEW>`: path to the static frontend directory, default `view`.
- `-l <LOGS>`: path to the log directory, default `logs`.
- `-i, --interval <SECONDS>`: seconds between ping requests, default `60`.
- `-t, --target-server <HOST>`: host or address to ping, default `1.1.1.1`.

Example:

```sh
cargo run --release -- 0.0.0.0:8080 \
  -v view/build \
  -l logs
  -i 30 \
  -t 8.8.8.8 \
```

## API

The backend exposes all API routes under `/api`.

- `GET /api/status`: returns current system load, memory usage, total memory, and average component temperature.
- `GET /api/pings`: returns ping samples from the log files.

`/api/pings` accepts these optional query parameters:

- `offset`: number of newest matching samples to skip, default `0`.
- `count`: maximum number of samples to return, default `60`.
- `start`: earliest Unix timestamp.
- `end`: latest Unix timestamp.

Example:

```sh
curl 'http://127.0.0.1:8080/api/pings?count=120'
```

## Logs

Ping entries are stored as plain text files named `YYMMDD.txt` in the configured log directory. Each line contains a Unix timestamp and the measured latency in milliseconds:

```text
1626457680 11.5
1626457740 1000.0
```

A value of `1000.0` is used when the ping cannot be parsed or times out. The dashboard treats these samples as packet loss.

## Checks

Backend tests:

```sh
cargo test
```

Frontend checks:

```sh
cd view
bun run check
bun run lint
```

## Contributing & Issues

I warmly welcome:

- Bug reports
- Feature requests
- Pull requests

Please open issues or PRs on [GitHub](https://github.com/nwrenger/pong/issues).

## License

This project is licensed under the **LGPLv3 License**. See [LICENSE](https://github.com/nwrenger/pong/blob/main/LICENSE) for details.
