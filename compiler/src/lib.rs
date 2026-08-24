use crate::{codegen::CodegenState, inliner::InlinerState, lexer::LexerState, macros::MacroState, parser::ParserState, symtab::SymbolState};

pub mod codegen;
pub mod inliner;
pub mod lexer;
pub mod macros;
pub mod parser;
pub mod symtab;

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
    If {
        cond: Vec<Instruction>,
        then_branch: Vec<Instruction>,
        else_branch: Vec<Instruction>,
    },
    While {
        cond: Vec<Instruction>,
        body: Vec<Instruction>,
    },

    // Comparison
    Gt,
    Gte,
    Lt,
    Lte,
    Eq,
    Neq,

    // I/O
    Print,
    Input,
}

pub enum CompilerState {
    Lexer(LexerState),
    Parser(ParserState),
    Inliner(InlinerState),
    Symtab(SymbolState),
    Codegen(CodegenState),
    Macro(MacroState)
}

pub struct Compiler {
    diagnostics: Vec<u8>,
    pub state: CompilerState,
}

impl Compiler {
    pub fn new(program: String) -> Self {
        Compiler {
            diagnostics: vec![],
            state: CompilerState::Lexer(LexerState::new(program)),
        }
    }

    pub fn compile(&mut self) -> String {
        loop {
            match &mut self.state {
                CompilerState::Lexer(lexer_state) => {
                    lexer_state.run();
                    self.state = lexer_state.next()
                }
                CompilerState::Parser(parser_state) => {
                    parser_state.run();
                    self.state = parser_state.next()
                }
                CompilerState::Inliner(inliner_state) => {
                    inliner_state.run();
                    self.state = inliner_state.next()
                },
                CompilerState::Symtab(symbol_state) => {
                    symbol_state.run();
                    self.state = symbol_state.next()
                },
                CompilerState::Codegen(codegen_state) => {
                    codegen_state.run();
                    self.state = codegen_state.next()
                },
                CompilerState::Macro(macro_state) => {
                    macro_state.run();
                    return macro_state.raw_prog.clone();
                }
            }
        }
    }
}
