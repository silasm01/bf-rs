use criterion::{black_box, criterion_group, criterion_main, Criterion};
// use interpreter::bench::BenchInterpreter;
use interpreter::interpreter::Interpreter;

pub fn parser(c: &mut Criterion) {
    let program = "++++++++++[>++++++++++[>+++++++++++++[>+++++++++++++[>+++++++++++++[>+++++++++++++[>+[+]<-]<-]<-]<-]<-]<-],.".to_string();
    let mut interpreter = Interpreter::new();

    c.bench_function("Parser (Loading program)", |b| b.iter(|| {
        interpreter.load_program(&program);
    }));
}

criterion_group!(benches, parser);
criterion_main!(benches);