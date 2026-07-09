use criterion::{black_box, criterion_group, criterion_main, Criterion};
use interpreter::bench::BenchInterpreter;

pub fn end_to_end(c: &mut Criterion) {
    let program = "++++++++++[>++++++++++[>+++++++++++++[>+++++++++++++[>+++++++++++++[>+++++++++++++[>+[+]<-]<-]<-]<-]<-]<-],.".to_string();

    c.bench_function("End To End (E2E)", |b| b.iter(|| {
        let interpreter = BenchInterpreter::new();

        interpreter.load(program);


    
    }));
}

criterion_group!(benches, end_to_end);
criterion_main!(benches);