use std::{fmt::Write as _, hint::black_box};

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};

mod setup;

fn build_multiline_payload(events: usize) -> Vec<u8> {
    let mut payload = String::new();

    for index in 0..events {
        let _ = write!(
            payload,
            "event: patch\nid: line-{index}\ndata: alpha {index}\ndata: beta {index}\n\n"
        );
    }

    payload.into_bytes()
}

fn multiline(c: &mut Criterion) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("benchmark runtime");

    for events in [1, 32, 256] {
        let payload = build_multiline_payload(events);

        for chunk in setup::chunk_cases() {
            let chunks = setup::payload_chunks(payload.as_slice(), chunk.chunk_size);
            let mut group = c.benchmark_group("multiline");

            group.bench_with_input(
                format!("eventsource-stream: (events-{events}, {})", chunk.name),
                &chunks,
                |b, chunks| {
                    b.iter_batched(
                        || chunks.clone(),
                        |chunks| {
                            black_box(runtime.block_on(setup::consume_eventsource_stream(chunks)))
                        },
                        BatchSize::SmallInput,
                    );
                },
            );

            group.bench_with_input(
                format!("sseer: (events-{events}, {})", chunk.name),
                &chunks,
                |b, chunks| {
                    b.iter_batched(
                        || chunks.clone(),
                        |chunks| black_box(runtime.block_on(setup::consume_sseer(chunks))),
                        BatchSize::SmallInput,
                    );
                },
            );

            group.bench_with_input(
                format!("sse-core: (events-{events}, {})", chunk.name),
                &chunks,
                |b, chunks| {
                    b.iter_batched(
                        || chunks.clone(),
                        |chunks| black_box(runtime.block_on(setup::consume_sse_core(chunks))),
                        BatchSize::SmallInput,
                    );
                },
            );

            group.bench_with_input(
                format!("eventsrc: (events-{events}, {})", chunk.name),
                &chunks,
                |b, chunks| {
                    b.iter_batched(
                        || chunks.clone(),
                        |chunks| black_box(runtime.block_on(setup::consume_eventsrc(chunks))),
                        BatchSize::SmallInput,
                    );
                },
            );

            group.finish();
        }
    }
}

criterion_group!(benches, multiline);
criterion_main!(benches);
