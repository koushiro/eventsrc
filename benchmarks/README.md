# Benchmarks

Development-only benchmark crate for comparing `eventsrc` against other Rust
SSE implementations on the same in-memory SSE payloads.

- Hardware: Apple M1 Pro
- Toolchain: rustc 1.100.1 (20ddd0171 2026-11-25)

## Compared crates

- `eventsource-stream`
- `sse-core`
- `sseer`
- `eventsrc`

## What is measured

The benchmark focuses on the parser / byte-stream consumption path:

- fixed SSE payloads
- deterministic chunking patterns pre-built outside the timed loop (`b.iter_batched`)
- no real network or TLS
- no proxy, socket, or server jitter

This keeps the comparison centered on SSE parsing and stream adaptation rather
than HTTP stack variance or per-iteration chunk setup overhead.

## Scenarios

- `json_msg`
- `multiline`

Each scenario is executed with:

- `whole-buffer`
- `chunk-64`
- `chunk-7`

Both scenarios currently use `1/32/256` events.

## Results

### Criterion Time Estimates

| Scenario                                | `eventsource-stream` |     `sseer` |  `sse-core` |  `eventsrc` |
| --------------------------------------- | -------------------: | ----------: | ----------: | ----------: |
| `json_msg / events-1 / whole-buffer`    |          `575.33 ns` | `242.91 ns` | `369.65 ns` | `294.69 ns` |
| `json_msg / events-1 / chunk-64`        |          `561.85 ns` | `232.87 ns` | `379.43 ns` | `289.12 ns` |
| `json_msg / events-1 / chunk-7`         |          `1.2505 µs` | `634.92 ns` | `459.51 ns` | `387.25 ns` |
| `json_msg / events-32 / whole-buffer`   |          `16.519 µs` | `3.4158 µs` | `4.9095 µs` | `3.3872 µs` |
| `json_msg / events-32 / chunk-64`       |          `16.038 µs` | `4.6813 µs` | `5.5702 µs` | `3.8102 µs` |
| `json_msg / events-32 / chunk-7`        |          `38.751 µs` | `12.722 µs` | `8.3542 µs` | `6.7289 µs` |
| `json_msg / events-256 / whole-buffer`  |          `237.63 µs` | `27.065 µs` | `36.522 µs` | `25.952 µs` |
| `json_msg / events-256 / chunk-64`      |          `133.00 µs` | `37.415 µs` | `42.032 µs` | `30.395 µs` |
| `json_msg / events-256 / chunk-7`       |          `314.34 µs` | `90.269 µs` | `63.937 µs` | `52.844 µs` |
| `multiline / events-1 / whole-buffer`   |          `587.40 ns` | `292.35 ns` | `356.88 ns` | `380.07 ns` |
| `multiline / events-1 / chunk-64`       |          `601.16 ns` | `300.63 ns` | `363.89 ns` | `367.92 ns` |
| `multiline / events-1 / chunk-7`        |          `1.1793 µs` | `722.91 ns` | `414.58 ns` | `445.10 ns` |
| `multiline / events-32 / whole-buffer`  |          `19.033 µs` | `5.0807 µs` | `5.2129 µs` | `4.3053 µs` |
| `multiline / events-32 / chunk-64`      |          `17.275 µs` | `6.4912 µs` | `5.6761 µs` | `5.7523 µs` |
| `multiline / events-32 / chunk-7`       |          `36.719 µs` | `20.297 µs` | `7.8733 µs` | `7.3051 µs` |
| `multiline / events-256 / whole-buffer` |          `297.70 µs` | `39.626 µs` | `39.899 µs` | `30.102 µs` |
| `multiline / events-256 / chunk-64`     |          `145.21 µs` | `51.865 µs` | `44.323 µs` | `35.716 µs` |
| `multiline / events-256 / chunk-7`      |          `340.95 µs` | `146.01 µs` | `61.544 µs` | `57.534 µs` |

### json_msg

```bash
cargo bench --bench json_msg -- --quiet
# Or `just bench json_msg`
```

<details>
<summary>Raw Criterion output</summary>

```text
json_msg/eventsource-stream: (events-1, whole-buffer)
                        time:   [565.41 ns 575.33 ns 585.55 ns]
json_msg/sseer: (events-1, whole-buffer)
                        time:   [237.71 ns 242.91 ns 250.57 ns]
json_msg/sse-core: (events-1, whole-buffer)
                        time:   [367.87 ns 369.65 ns 371.75 ns]
json_msg/eventsrc: (events-1, whole-buffer)
                        time:   [289.79 ns 294.69 ns 300.41 ns]

json_msg/eventsource-stream: (events-1, chunk-64)
                        time:   [554.52 ns 561.85 ns 568.77 ns]
json_msg/sseer: (events-1, chunk-64)
                        time:   [231.90 ns 232.87 ns 233.99 ns]
json_msg/sse-core: (events-1, chunk-64)
                        time:   [372.93 ns 379.43 ns 388.08 ns]
json_msg/eventsrc: (events-1, chunk-64)
                        time:   [285.48 ns 289.12 ns 293.11 ns]

json_msg/eventsource-stream: (events-1, chunk-7)
                        time:   [1.2367 µs 1.2505 µs 1.2648 µs]
json_msg/sseer: (events-1, chunk-7)
                        time:   [606.97 ns 634.92 ns 670.80 ns]
json_msg/sse-core: (events-1, chunk-7)
                        time:   [457.45 ns 459.51 ns 461.75 ns]
json_msg/eventsrc: (events-1, chunk-7)
                        time:   [382.89 ns 387.25 ns 391.95 ns]

json_msg/eventsource-stream: (events-32, whole-buffer)
                        time:   [16.368 µs 16.519 µs 16.703 µs]
json_msg/sseer: (events-32, whole-buffer)
                        time:   [3.3832 µs 3.4158 µs 3.4638 µs]
json_msg/sse-core: (events-32, whole-buffer)
                        time:   [4.8887 µs 4.9095 µs 4.9321 µs]
json_msg/eventsrc: (events-32, whole-buffer)
                        time:   [3.3640 µs 3.3872 µs 3.4220 µs]

json_msg/eventsource-stream: (events-32, chunk-64)
                        time:   [15.909 µs 16.038 µs 16.200 µs]
json_msg/sseer: (events-32, chunk-64)
                        time:   [4.5471 µs 4.6813 µs 4.8427 µs]
json_msg/sse-core: (events-32, chunk-64)
                        time:   [5.5262 µs 5.5702 µs 5.6180 µs]
json_msg/eventsrc: (events-32, chunk-64)
                        time:   [3.7396 µs 3.8102 µs 3.9178 µs]

json_msg/eventsource-stream: (events-32, chunk-7)
                        time:   [38.611 µs 38.751 µs 38.907 µs]
json_msg/sseer: (events-32, chunk-7)
                        time:   [12.613 µs 12.722 µs 12.858 µs]
json_msg/sse-core: (events-32, chunk-7)
                        time:   [8.3218 µs 8.3542 µs 8.3901 µs]
json_msg/eventsrc: (events-32, chunk-7)
                        time:   [6.6809 µs 6.7289 µs 6.7882 µs]

json_msg/eventsource-stream: (events-256, whole-buffer)
                        time:   [236.41 µs 237.63 µs 238.98 µs]
json_msg/sseer: (events-256, whole-buffer)
                        time:   [26.392 µs 27.065 µs 28.001 µs]
json_msg/sse-core: (events-256, whole-buffer)
                        time:   [36.178 µs 36.522 µs 37.016 µs]
json_msg/eventsrc: (events-256, whole-buffer)
                        time:   [25.847 µs 25.952 µs 26.077 µs]

json_msg/eventsource-stream: (events-256, chunk-64)
                        time:   [128.91 µs 133.00 µs 138.82 µs]
json_msg/sseer: (events-256, chunk-64)
                        time:   [37.229 µs 37.415 µs 37.610 µs]
json_msg/sse-core: (events-256, chunk-64)
                        time:   [41.833 µs 42.032 µs 42.256 µs]
json_msg/eventsrc: (events-256, chunk-64)
                        time:   [29.725 µs 30.395 µs 31.582 µs]

json_msg/eventsource-stream: (events-256, chunk-7)
                        time:   [311.60 µs 314.34 µs 318.35 µs]
json_msg/sseer: (events-256, chunk-7)
                        time:   [89.741 µs 90.269 µs 90.842 µs]
json_msg/sse-core: (events-256, chunk-7)
                        time:   [63.430 µs 63.937 µs 64.584 µs]
json_msg/eventsrc: (events-256, chunk-7)
                        time:   [52.479 µs 52.844 µs 53.246 µs]
```

</details>

### multiline

```bash
cargo bench --bench multiline -- --quiet
# Or `just bench multiline`
```

<details>
<summary>Raw Criterion output</summary>

```text
multiline/eventsource-stream: (events-1, whole-buffer)
                        time:   [579.93 ns 587.40 ns 594.61 ns]
multiline/sseer: (events-1, whole-buffer)
                        time:   [285.02 ns 292.35 ns 302.06 ns]
multiline/sse-core: (events-1, whole-buffer)
                        time:   [355.14 ns 356.88 ns 358.90 ns]
multiline/eventsrc: (events-1, whole-buffer)
                        time:   [371.06 ns 380.07 ns 392.82 ns]

multiline/eventsource-stream: (events-1, chunk-64)
                        time:   [585.96 ns 601.16 ns 621.75 ns]
multiline/sseer: (events-1, chunk-64)
                        time:   [290.93 ns 300.63 ns 314.57 ns]
multiline/sse-core: (events-1, chunk-64)
                        time:   [360.71 ns 363.89 ns 367.61 ns]
multiline/eventsrc: (events-1, chunk-64)
                        time:   [363.10 ns 367.92 ns 373.25 ns]

multiline/eventsource-stream: (events-1, chunk-7)
                        time:   [1.1707 µs 1.1793 µs 1.1879 µs]
multiline/sseer: (events-1, chunk-7)
                        time:   [701.07 ns 722.91 ns 753.08 ns]
multiline/sse-core: (events-1, chunk-7)
                        time:   [411.25 ns 414.58 ns 418.49 ns]
multiline/eventsrc: (events-1, chunk-7)
                        time:   [424.12 ns 445.10 ns 473.46 ns]

multiline/eventsource-stream: (events-32, whole-buffer)
                        time:   [18.719 µs 19.033 µs 19.537 µs]
multiline/sseer: (events-32, whole-buffer)
                        time:   [5.0584 µs 5.0807 µs 5.1068 µs]
multiline/sse-core: (events-32, whole-buffer)
                        time:   [5.1888 µs 5.2129 µs 5.2401 µs]
multiline/eventsrc: (events-32, whole-buffer)
                        time:   [4.2374 µs 4.3053 µs 4.3892 µs]

multiline/eventsource-stream: (events-32, chunk-64)
                        time:   [17.146 µs 17.275 µs 17.417 µs]
multiline/sseer: (events-32, chunk-64)
                        time:   [6.4415 µs 6.4912 µs 6.5506 µs]
multiline/sse-core: (events-32, chunk-64)
                        time:   [5.6604 µs 5.6761 µs 5.6931 µs]
multiline/eventsrc: (events-32, chunk-64)
                        time:   [5.2537 µs 5.7523 µs 6.3324 µs]

multiline/eventsource-stream: (events-32, chunk-7)
                        time:   [36.547 µs 36.719 µs 36.913 µs]
multiline/sseer: (events-32, chunk-7)
                        time:   [18.635 µs 20.297 µs 22.587 µs]
multiline/sse-core: (events-32, chunk-7)
                        time:   [7.8129 µs 7.8733 µs 7.9450 µs]
multiline/eventsrc: (events-32, chunk-7)
                        time:   [7.1955 µs 7.3051 µs 7.4661 µs]

multiline/eventsource-stream: (events-256, whole-buffer)
                        time:   [279.84 µs 297.70 µs 322.78 µs]
multiline/sseer: (events-256, whole-buffer)
                        time:   [39.350 µs 39.626 µs 39.943 µs]
multiline/sse-core: (events-256, whole-buffer)
                        time:   [39.129 µs 39.899 µs 41.090 µs]
multiline/eventsrc: (events-256, whole-buffer)
                        time:   [29.955 µs 30.102 µs 30.277 µs]

multiline/eventsource-stream: (events-256, chunk-64)
                        time:   [143.72 µs 145.21 µs 147.11 µs]
multiline/sseer: (events-256, chunk-64)
                        time:   [51.678 µs 51.865 µs 52.077 µs]
multiline/sse-core: (events-256, chunk-64)
                        time:   [43.791 µs 44.323 µs 45.031 µs]
multiline/eventsrc: (events-256, chunk-64)
                        time:   [35.312 µs 35.716 µs 36.301 µs]

multiline/eventsource-stream: (events-256, chunk-7)
                        time:   [328.50 µs 340.95 µs 357.06 µs]
multiline/sseer: (events-256, chunk-7)
                        time:   [144.79 µs 146.01 µs 147.57 µs]
multiline/sse-core: (events-256, chunk-7)
                        time:   [61.214 µs 61.544 µs 61.913 µs]
multiline/eventsrc: (events-256, chunk-7)
                        time:   [57.278 µs 57.534 µs 57.811 µs]
```

</details>
