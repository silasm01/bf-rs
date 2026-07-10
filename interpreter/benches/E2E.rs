use std::{fs, time::Duration};

use criterion::{black_box, criterion_group, criterion_main, Criterion};
// use interpreter::bench::BenchInterpreter;
use interpreter::interpreter::Interpreter;

pub fn end_to_end(c: &mut Criterion) {
    let program = fs::read_to_string("test_progs/mandelbrot.bf").unwrap();

    let mut group = c.benchmark_group("Heavy Benchmarks");
    group.sample_size(10);
    group.measurement_time(Duration::from_secs(200));

    group.bench_function("End To End (E2E)", |b| b.iter(|| {
        let mut interpreter = Interpreter::new();

        interpreter.load_program(&program);

        interpreter.run();
    
    }));
}

criterion_group!(benches, end_to_end);
criterion_main!(benches);