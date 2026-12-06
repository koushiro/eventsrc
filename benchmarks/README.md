# Benchmarks

Development-only benchmark crate for comparing `eventsrc` against other Rust
SSE implementations on the same in-memory SSE payloads.

- Hardware: Apple M1 Pro
- Toolchain: rustc 1.100.0 (0ef1bc386 2026-11-09)

## Compared crates

- `eventsource-stream`
- `sse-core`
- `sseer`
- `eventsrc`

## What is measured

The benchmark focuses on the parser / byte-stream consumption path:

- fixed SSE payloads
- deterministic chunking patterns
- no real network or TLS
- no proxy, socket, or server jitter

This keeps the comparison centered on SSE parsing and stream adaptation rather
than HTTP stack variance.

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
| `json_msg / events-1 / whole-buffer`    |          `604.12 ns` | `307.48 ns` | `403.19 ns` | `292.46 ns` |
| `json_msg / events-1 / chunk-64`        |          `591.68 ns` | `301.32 ns` | `407.04 ns` | `293.49 ns` |
| `json_msg / events-1 / chunk-7`         |          `1.5108 µs` | `877.27 ns` | `745.16 ns` | `816.09 ns` |
| `json_msg / events-32 / whole-buffer`   |          `16.731 µs` | `4.8327 µs` | `5.0455 µs` | `3.9666 µs` |
| `json_msg / events-32 / chunk-64`       |          `17.294 µs` | `7.4519 µs` | `6.2586 µs` | `6.1520 µs` |
| `json_msg / events-32 / chunk-7`        |          `47.062 µs` | `19.589 µs` | `13.927 µs` | `17.080 µs` |
| `json_msg / events-256 / whole-buffer`  |          `325.48 µs` | `36.191 µs` | `37.960 µs` | `33.741 µs` |
| `json_msg / events-256 / chunk-64`      |          `134.51 µs` | `56.597 µs` | `48.111 µs` | `46.838 µs` |
| `json_msg / events-256 / chunk-7`       |          `387.98 µs` | `159.18 µs` | `123.67 µs` | `187.50 µs` |
| `multiline / events-1 / whole-buffer`   |          `651.39 ns` | `515.41 ns` | `504.05 ns` | `407.85 ns` |
| `multiline / events-1 / chunk-64`       |          `739.11 ns` | `385.98 ns` | `405.17 ns` | `384.15 ns` |
| `multiline / events-1 / chunk-7`        |          `1.4257 µs` | `1.0299 µs` | `624.44 ns` | `951.77 ns` |
| `multiline / events-32 / whole-buffer`  |          `21.763 µs` | `6.4533 µs` | `5.7306 µs` | `5.6770 µs` |
| `multiline / events-32 / chunk-64`      |          `18.628 µs` | `10.830 µs` | `7.0970 µs` | `8.6058 µs` |
| `multiline / events-32 / chunk-7`       |          `43.489 µs` | `24.708 µs` | `14.085 µs` | `28.899 µs` |
| `multiline / events-256 / whole-buffer` |          `295.01 µs` | `56.048 µs` | `40.046 µs` | `49.491 µs` |
| `multiline / events-256 / chunk-64`     |          `159.62 µs` | `74.994 µs` | `50.945 µs` | `57.371 µs` |
| `multiline / events-256 / chunk-7`      |          `372.55 µs` | `203.56 µs` | `111.18 µs` | `176.57 µs` |

### json_msg

```bash
cargo bench --bench json_msg -- --quiet
# Or `just bench json_msg`
```

```text
json_msg/eventsource-stream: (events-1, whole-buffer)
                        time:   [591.48 ns 604.12 ns 619.27 ns]
json_msg/sseer: (events-1, whole-buffer)
                        time:   [303.60 ns 307.48 ns 312.04 ns]
json_msg/sse-core: (events-1, whole-buffer)
                        time:   [399.48 ns 403.19 ns 407.87 ns]
json_msg/eventsrc: (events-1, whole-buffer)
                        time:   [289.12 ns 292.46 ns 296.28 ns]

json_msg/eventsource-stream: (events-1, chunk-64)
                        time:   [580.98 ns 591.68 ns 604.86 ns]
json_msg/sseer: (events-1, chunk-64)
                        time:   [298.68 ns 301.32 ns 304.67 ns]
json_msg/sse-core: (events-1, chunk-64)
                        time:   [402.71 ns 407.04 ns 412.37 ns]
json_msg/eventsrc: (events-1, chunk-64)
                        time:   [290.28 ns 293.49 ns 297.07 ns]

json_msg/eventsource-stream: (events-1, chunk-7)
                        time:   [1.4693 µs 1.5108 µs 1.5645 µs]
json_msg/sseer: (events-1, chunk-7)
                        time:   [872.07 ns 877.27 ns 882.81 ns]
json_msg/sse-core: (events-1, chunk-7)
                        time:   [693.24 ns 745.16 ns 819.85 ns]
json_msg/eventsrc: (events-1, chunk-7)
                        time:   [801.79 ns 816.09 ns 833.59 ns]

json_msg/eventsource-stream: (events-32, whole-buffer)
                        time:   [16.584 µs 16.731 µs 16.895 µs]
json_msg/sseer: (events-32, whole-buffer)
                        time:   [4.6418 µs 4.8327 µs 5.1796 µs]
json_msg/sse-core: (events-32, whole-buffer)
                        time:   [5.0203 µs 5.0455 µs 5.0720 µs]
json_msg/eventsrc: (events-32, whole-buffer)
                        time:   [3.9353 µs 3.9666 µs 4.0045 µs]

json_msg/eventsource-stream: (events-32, chunk-64)
                        time:   [16.732 µs 17.294 µs 18.276 µs]
json_msg/sseer: (events-32, chunk-64)
                        time:   [7.3913 µs 7.4519 µs 7.5235 µs]
json_msg/sse-core: (events-32, chunk-64)
                        time:   [6.2158 µs 6.2586 µs 6.3069 µs]
json_msg/eventsrc: (events-32, chunk-64)
                        time:   [5.9525 µs 6.1520 µs 6.4316 µs]

json_msg/eventsource-stream: (events-32, chunk-7)
                        time:   [45.645 µs 47.062 µs 49.160 µs]
json_msg/sseer: (events-32, chunk-7)
                        time:   [19.328 µs 19.589 µs 19.933 µs]
json_msg/sse-core: (events-32, chunk-7)
                        time:   [13.807 µs 13.927 µs 14.070 µs]
json_msg/eventsrc: (events-32, chunk-7)
                        time:   [16.989 µs 17.080 µs 17.171 µs]

json_msg/eventsource-stream: (events-256, whole-buffer)
                        time:   [278.45 µs 325.48 µs 386.82 µs]
json_msg/sseer: (events-256, whole-buffer)
                        time:   [35.914 µs 36.191 µs 36.526 µs]
json_msg/sse-core: (events-256, whole-buffer)
                        time:   [37.397 µs 37.960 µs 38.631 µs]
json_msg/eventsrc: (events-256, whole-buffer)
                        time:   [31.677 µs 33.741 µs 37.154 µs]

json_msg/eventsource-stream: (events-256, chunk-64)
                        time:   [133.58 µs 134.51 µs 135.56 µs]
json_msg/sseer: (events-256, chunk-64)
                        time:   [56.082 µs 56.597 µs 57.304 µs]
json_msg/sse-core: (events-256, chunk-64)
                        time:   [47.527 µs 48.111 µs 48.809 µs]
json_msg/eventsrc: (events-256, chunk-64)
                        time:   [45.954 µs 46.838 µs 48.101 µs]

json_msg/eventsource-stream: (events-256, chunk-7)
                        time:   [380.52 µs 387.98 µs 396.63 µs]
json_msg/sseer: (events-256, chunk-7)
                        time:   [157.96 µs 159.18 µs 160.94 µs]
json_msg/sse-core: (events-256, chunk-7)
                        time:   [117.56 µs 123.67 µs 132.33 µs]
json_msg/eventsrc: (events-256, chunk-7)
                        time:   [172.15 µs 187.50 µs 207.21 µs]
```

### multiline

```bash
cargo bench --bench multiline -- --quiet
# Or `just bench multiline`
```

```text
multiline/eventsource-stream: (events-1, whole-buffer)
                        time:   [617.83 ns 651.39 ns 712.78 ns]
multiline/sseer: (events-1, whole-buffer)
                        time:   [457.82 ns 515.41 ns 590.92 ns]
multiline/sse-core: (events-1, whole-buffer)
                        time:   [451.63 ns 504.05 ns 562.91 ns]
multiline/eventsrc: (events-1, whole-buffer)
                        time:   [392.58 ns 407.85 ns 425.45 ns]

multiline/eventsource-stream: (events-1, chunk-64)
                        time:   [668.44 ns 739.11 ns 827.28 ns]
multiline/sseer: (events-1, chunk-64)
                        time:   [379.88 ns 385.98 ns 393.11 ns]
multiline/sse-core: (events-1, chunk-64)
                        time:   [400.36 ns 405.17 ns 410.65 ns]
multiline/eventsrc: (events-1, chunk-64)
                        time:   [372.97 ns 384.15 ns 397.93 ns]

multiline/eventsource-stream: (events-1, chunk-7)
                        time:   [1.4007 µs 1.4257 µs 1.4525 µs]
multiline/sseer: (events-1, chunk-7)
                        time:   [977.33 ns 1.0299 µs 1.1042 µs]
multiline/sse-core: (events-1, chunk-7)
                        time:   [613.07 ns 624.44 ns 637.48 ns]
multiline/eventsrc: (events-1, chunk-7)
                        time:   [912.92 ns 951.77 ns 1.0024 µs]

multiline/eventsource-stream: (events-32, whole-buffer)
                        time:   [20.555 µs 21.763 µs 23.276 µs]
multiline/sseer: (events-32, whole-buffer)
                        time:   [6.3064 µs 6.4533 µs 6.6171 µs]
multiline/sse-core: (events-32, whole-buffer)
                        time:   [5.5881 µs 5.7306 µs 5.8958 µs]
multiline/eventsrc: (events-32, whole-buffer)
                        time:   [5.5828 µs 5.6770 µs 5.7881 µs]

multiline/eventsource-stream: (events-32, chunk-64)
                        time:   [18.386 µs 18.628 µs 18.910 µs]
multiline/sseer: (events-32, chunk-64)
                        time:   [10.208 µs 10.830 µs 11.681 µs]
multiline/sse-core: (events-32, chunk-64)
                        time:   [6.8654 µs 7.0970 µs 7.4000 µs]
multiline/eventsrc: (events-32, chunk-64)
                        time:   [7.9431 µs 8.6058 µs 9.5431 µs]

multiline/eventsource-stream: (events-32, chunk-7)
                        time:   [43.043 µs 43.489 µs 44.011 µs]
multiline/sseer: (events-32, chunk-7)
                        time:   [24.328 µs 24.708 µs 25.122 µs]
multiline/sse-core: (events-32, chunk-7)
                        time:   [13.778 µs 14.085 µs 14.437 µs]
multiline/eventsrc: (events-32, chunk-7)
                        time:   [25.979 µs 28.899 µs 32.707 µs]

multiline/eventsource-stream: (events-256, whole-buffer)
                        time:   [290.31 µs 295.01 µs 300.78 µs]
multiline/sseer: (events-256, whole-buffer)
                        time:   [51.742 µs 56.048 µs 62.145 µs]
multiline/sse-core: (events-256, whole-buffer)
                        time:   [39.575 µs 40.046 µs 40.654 µs]
multiline/eventsrc: (events-256, whole-buffer)
                        time:   [44.168 µs 49.491 µs 57.350 µs]

multiline/eventsource-stream: (events-256, chunk-64)
                        time:   [154.04 µs 159.62 µs 167.80 µs]
multiline/sseer: (events-256, chunk-64)
                        time:   [74.326 µs 74.994 µs 75.758 µs]
multiline/sse-core: (events-256, chunk-64)
                        time:   [49.294 µs 50.945 µs 53.605 µs]
multiline/eventsrc: (events-256, chunk-64)
                        time:   [56.867 µs 57.371 µs 57.920 µs]

multiline/eventsource-stream: (events-256, chunk-7)
                        time:   [366.76 µs 372.55 µs 379.46 µs]
multiline/sseer: (events-256, chunk-7)
                        time:   [198.25 µs 203.56 µs 210.64 µs]
multiline/sse-core: (events-256, chunk-7)
                        time:   [110.07 µs 111.18 µs 112.59 µs]
multiline/eventsrc: (events-256, chunk-7)
                        time:   [175.10 µs 176.57 µs 178.45 µs]
```
