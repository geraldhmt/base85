// start bench with
// cargo bench --message-format=short --bench=encode
// cargo bench --message-format=short --bench=encode --features only_safe

use base85::*;
use criterion::{criterion_group, criterion_main, Criterion};
use rand::{rngs::ThreadRng, Rng};
use std::hint::black_box;

fn encode_benchmark(c: &mut Criterion) {
    let mut test_data = vec![0; 0x100000];
    ThreadRng::default().fill_bytes(&mut test_data);
    let encoded = encode(&test_data);
    c.bench_function("encoder", |b| {
        b.iter(|| {
            let _ = encode(black_box(&test_data));
        })
    });

    c.bench_function("encoder_prime", |b| {
        b.iter(|| {
            let _ = encode(black_box(&test_data[..100003]));
        })
    });

    c.bench_function("encoder_1K", |b| {
        b.iter(|| {
            let _ = encode(black_box(&test_data[..1024]));
        })
    });

    c.bench_function("encoder_32B", |b| {
        b.iter(|| {
            let _ = encode(black_box(&test_data[..32]));
        })
    });

    c.bench_function("decoder", |b| {
        b.iter(|| {
            let _ = decode(black_box(&encoded.as_bytes()));
        })
    });
}

criterion_group!(benches, encode_benchmark);
criterion_main!(benches);
