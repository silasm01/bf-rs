use std::iter::Peekable;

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

pub fn lex(program: String) -> Vec<Token> {
    let mut peek_program = program.chars().peekable();

    let mut lexed: Vec<Token> = vec![];

    loop {
        let token: Option<Token> = match peek_program.peek() {
            Some('/') => lex_comment(&mut peek_program),
            Some(c) if c.is_ascii_digit() => lex_number(&mut peek_program),
            Some(c) if c.is_alphabetic() || *c == '_' => lex_ident_keyword(&mut peek_program),

            Some('+') => {
                peek_program.next();
                Some(Token::Plus)
            }
            Some('-') => {
                peek_program.next();
                Some(Token::Minus)
            }
            Some('*') => {
                peek_program.next();
                Some(Token::Star)
            }
            Some(',') => {
                peek_program.next();
                Some(Token::Comma)
            }
            Some('=') => {
                peek_program.next();
                if *peek_program.peek().unwrap() == '=' {
                    peek_program.next();

                    Some(Token::Eq)
                } else {
                    Some(Token::Assign)
                }
            }
            Some('!') => {
                peek_program.next();
                if *peek_program.peek().unwrap() == '=' {
                    peek_program.next();

                    Some(Token::Neq)
                } else {
                    None
                }
            }
            Some('<') => {
                peek_program.next();
                if *peek_program.peek().unwrap() == '=' {
                    peek_program.next();

                    Some(Token::Lte)
                } else {
                    Some(Token::Lt)
                }
            }
            Some('>') => {
                peek_program.next();
                if *peek_program.peek().unwrap() == '=' {
                    peek_program.next();

                    Some(Token::Gte)
                } else {
                    Some(Token::Gt)
                }
            }
            Some('(') => {
                peek_program.next();
                Some(Token::LParen)
            }
            Some(')') => {
                peek_program.next();
                Some(Token::RParen)
            }
            Some('{') => {
                peek_program.next();
                Some(Token::LBrace)
            }
            Some('}') => {
                peek_program.next();
                Some(Token::RBrace)
            }
            Some(';') => {
                peek_program.next();
                Some(Token::Semi)
            }

            None => Some(Token::Eof),

            _ => {
                // println!("ERRORED: {:?}", peek_program.peek().unwrap());
                peek_program.next();
                None
            }
        };

        if let Some(tok) = token {
            if tok == Token::Eof {
                lexed.push(tok);
                return lexed;
            }

            // println!("Lexed:  {:?}", lexed);

            lexed.push(tok);
        }
    }
}

fn lex_comment(peek_program: &mut Peekable<impl Iterator<Item = char>>) -> Option<Token> {
    peek_program.next();
    if peek_program.peek().unwrap() == &'/' {
        peek_program.next();
        while peek_program.peek().unwrap() != &'\n' {
            peek_program.next();

            if peek_program.peek() == None {
                return None;
            }
        }
    }

    None
}

fn lex_number(peek_program: &mut Peekable<impl Iterator<Item = char>>) -> Option<Token> {
    let mut number: u32 = 0;
    while peek_program.peek().unwrap().is_ascii_digit() {
        number *= 10;
        number += peek_program.peek().unwrap().to_digit(10).unwrap();
        peek_program.next();
    }

    Some(Token::IntLit(number))
}

fn lex_ident_keyword(peek_program: &mut Peekable<impl Iterator<Item = char>>) -> Option<Token> {
    let mut text: String = String::new();

    while peek_program.peek().unwrap().is_alphanumeric() || *peek_program.peek().unwrap() == '_' {
        text.push(*peek_program.peek().unwrap());
        peek_program.next();
    }

    Some(match text.as_str() {
        "let" => Token::Let,
        "if" => Token::If,
        "while" => Token::While,
        "fn" => Token::Fn,
        "else" => Token::Else,
        "return" => Token::Return,
        _ => Token::Ident(text),
    })
}
