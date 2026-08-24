pub mod lexer;
pub mod parser;
pub mod inliner;
pub mod symtab;
pub mod codegen;
pub mod macros;

#[derive(Debug, Clone)]
pub enum Instruction {
    // Stack manipulation
    Push(u8),
    Pop,
    Dup,

    // Locals
    Load(usize),
    Store(usize),

    // Arithmetic
    Add,
    Sub,
    Mul,

    // Control flow
    If { cond: Vec<Instruction>, then_branch: Vec<Instruction>, else_branch: Vec<Instruction>},
    While { cond: Vec<Instruction>, body: Vec<Instruction> },

    // Comparison
    Gt,
    Gte,
    Lt,
    Lte,
    Eq,
    Neq,

    // I/O
    Print,
    Input
}