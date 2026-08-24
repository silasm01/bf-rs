use std::iter::Peekable;

use crate::{CompilerState, parser::ParserState};

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Fn,
    Let,
    If,
    Else,
    While,
    Return,

    // Literals & Identifiers
    IntLit(u32),
    Ident(String),

    // Operators
    Plus,
    Minus,
    Star,
    Assign, // =
    Eq,     // ==
    Neq,    // !=
    Lt,     // <
    Lte,    // <=
    Gt,     // >
    Gte,    // >=

    // Punctuation
    LParen, // (
    RParen, // )
    LBrace, // {
    RBrace, // }
    Semi,   // ;
    Comma,  // ,

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone)]
pub struct Piece {
    pub token: Token,
    pub span: Span,
}

pub struct LexerState {
    program: String,
    pos: usize,
    pub lexed: Vec<Piece>
}

impl LexerState {
    pub fn new(program: String) -> Self {
        Self { program, pos: 0, lexed: vec![] }
    }

    pub fn next(&self) -> CompilerState {
        // let t: Vec<Token> = self.lexed.iter().map(|f| f.token.clone()).collect();
        CompilerState::Parser(ParserState { tokens: self.lexed.clone().into_iter().peekable(), parsed: vec![], functions: vec![] })
    }

    fn lex_comment(&mut self, peek_program: &mut Peekable<impl Iterator<Item = char>>) -> Option<Piece> {
        peek_program.next();
        self.pos += 1;
        if peek_program.peek().unwrap() == &'/' {
            peek_program.next();
            self.pos += 1;
            while peek_program.peek().unwrap() != &'\n' {
                peek_program.next();
                self.pos += 1;

                if peek_program.peek() == None {
                    return None;
                }
            }
        }

        None
    }

    pub fn lex_number(&mut self, peek_program: &mut Peekable<impl Iterator<Item = char>>) -> Option<Piece> {
        let start = self.pos;
        let mut number: u32 = 0;
        while peek_program.peek().unwrap().is_ascii_digit() {
            number *= 10;
            number += peek_program.peek().unwrap().to_digit(10).unwrap();
            peek_program.next();
            self.pos += 1;
        }

        let end = self.pos;

        Some(Piece {token: Token::IntLit(number), span: Span { start, end }})
    }
    
    fn lex_ident_keyword(&mut self, peek_program: &mut Peekable<impl Iterator<Item = char>>) -> Option<Piece> {
        let mut text: String = String::new();

        let start = self.pos;

        while peek_program.peek().unwrap().is_alphanumeric() || *peek_program.peek().unwrap() == '_' {
            text.push(*peek_program.peek().unwrap());
            peek_program.next();
            self.pos += 1;
        }

        let end = self.pos;

        Some(Piece { token: match text.as_str() {
            "let" => Token::Let,
            "if" => Token::If,
            "while" => Token::While,
            "fn" => Token::Fn,
            "else" => Token::Else,
            "return" => Token::Return,
            _ => Token::Ident(text),
        }, span: Span { start, end } })
    }

    pub fn run(&mut self) {
        let program = self.program.clone();
        let mut peek_program = program.chars().peekable();

        let mut lexed: Vec<Piece> = vec![];

        loop {
            let piece: Option<Piece> = match peek_program.peek() {
                Some('/') => self.lex_comment(&mut peek_program),
                Some(c) if c.is_ascii_digit() => self.lex_number(&mut peek_program),
                Some(c) if c.is_alphabetic() || *c == '_' => self.lex_ident_keyword(&mut peek_program),

                Some('+') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::Plus, span: Span { start: self.pos-1, end: self.pos } })
                },
                Some('-') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::Minus, span: Span { start: self.pos-1, end: self.pos } })
                },
                Some('*') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::Star, span: Span { start: self.pos-1, end: self.pos } })
                },
                Some(',') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::Comma, span: Span { start: self.pos-1, end: self.pos } })
                },
                Some('=') => {
                    let start = self.pos;
                    peek_program.next();
                    if *peek_program.peek().unwrap() == '=' {
                        peek_program.next();
                        self.pos += 1;

                        Some(Piece { token: Token::Eq, span: Span { start, end: self.pos } })
                    } else {
                        Some(Piece { token: Token::Assign, span: Span { start, end: start+1 } })
                    }
                }
                Some('!') => {
                    let start = self.pos;
                    peek_program.next();
                    self.pos += 1;
                    if *peek_program.peek().unwrap() == '=' {
                        peek_program.next();
                        self.pos += 1;

                        Some(Piece { token: Token::Neq, span: Span { start, end: self.pos } })
                    } else {
                        None
                    }
                }
                Some('<') => {
                    let start = self.pos;
                    peek_program.next();
                    self.pos += 1;
                    if *peek_program.peek().unwrap() == '=' {
                        peek_program.next();
                        self.pos += 1;

                        Some(Piece { token: Token::Lte, span: Span { start, end: self.pos } })
                    } else {
                        Some(Piece { token: Token::Lt, span: Span { start, end: self.pos } })
                    }
                }
                Some('>') => {
                    let start = self.pos;
                    peek_program.next();
                    self.pos += 1;
                    if *peek_program.peek().unwrap() == '=' {
                        peek_program.next();
                        self.pos += 1;

                        Some(Piece { token: Token::Gte, span: Span { start, end: self.pos } })

                    } else {
                        Some(Piece { token: Token::Lt, span: Span { start, end: self.pos } })
                    }
                }
                Some('(') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::LParen, span: Span { start: self.pos-1, end: self.pos } })
                }
                Some(')') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::RParen, span: Span { start: self.pos-1, end: self.pos } })
                }
                Some('{') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::LBrace, span: Span { start: self.pos-1, end: self.pos } })
                }
                Some('}') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::RBrace, span: Span { start: self.pos-1, end: self.pos } })
                }
                Some(';') => {
                    peek_program.next();
                    self.pos += 1;
                    Some(Piece { token: Token::Semi, span: Span { start: self.pos-1, end: self.pos } })
                }
                None => Some(Piece { token: Token::Eof, span: Span { start: self.pos, end: self.pos } }),
                _ => {
                    // println!("ERRORED: {:?}", peek_program.peek().unwrap());
                    peek_program.next();
                    self.pos += 1;
                    None
                }
            };

            if let Some(pie) = piece {
                if pie.token == Token::Eof {
                    lexed.push(pie);
                    self.lexed = lexed;

                    return;
                }

                lexed.push(pie);
            }
        }
    }
}