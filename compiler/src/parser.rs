// statement   := let_stmt | if_stmt | while_stmt | return_stmt | expr_stmt
// let_stmt    := "let" IDENT "=" expression ";"
// if_stmt     := "if" "(" expression ")" block ("else" block)?
// while_stmt  := "while" "(" expression ")" block
// block       := "{" statement* "}"
// expression  := comparison
// comparison  := term (("<" | "<=" | ">" | ">=" | "==" | "!=") term)*
// term        := factor (("+" | "-") factor)*
// factor      := primary (("*") primary)*
// primary     := IDENT | INT | "(" expression ")" | IDENT "(" args ")"

use std::{collections::HashMap, iter::Peekable, mem::discriminant, vec};

use crate::{
    CompilerState, inliner::InlinerState, lexer::{
        Piece, Span, Token::{self},
    },
};

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    FnDeclare(String, Vec<String>, Vec<ParsedPiece>),
    Let(String, Expression),
    Assign(String, Expression),
    If(Expression, Vec<ParsedPiece>, Option<Vec<ParsedPiece>>),
    While(Expression, Vec<ParsedPiece>),
    ExpressionStatement(Expression),
    Return(Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    IntLit(u32),
    Ident(String),
    Binary(BinOp, Box<Expression>, Box<Expression>),
    Call(String, Vec<Expression>),
    Block(Vec<ParsedPiece>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Lt,
    Lte,
    Gt,
    Gte,
    Eq,
    Neq,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedPiece {
    pub statement: Statement,
    pub span: Span
}

#[derive(Debug, Clone)]
pub struct ParserState {
    pub tokens: Peekable<std::vec::IntoIter<Piece>>,
    pub parsed: Vec<ParsedPiece>,
    pub functions: Vec<Statement>,
}

impl ParserState {
    pub fn next(&self) -> CompilerState {
        CompilerState::Inliner(InlinerState {
            parsed: self.parsed.clone(),
            functions: self.functions.clone(),
            inlined_statements: vec![],
            counter: 0,
            renamed_locals: HashMap::new()
        })
    }

    fn expect(&mut self, t: Token) {
        if self.tokens.peek().unwrap().token != t {
            panic!(
                "expected {:?}, got {:?}",
                t,
                self.tokens.peek().unwrap().token
            );
        }
        self.tokens.next();
    }

    pub fn run(&mut self) {
        while self.tokens.peek().unwrap().token != Token::Eof {
            let t = self.parse_statement().unwrap().clone();

            if discriminant(&t.statement)
                == discriminant(&Statement::FnDeclare(String::from(""), vec![], vec![]))
            {
                self.functions.push(t.statement);
            } else {
                self.parsed.push(t);
            }
        }
    }

    pub fn parse_statement(&mut self) -> Option<ParsedPiece> {
        if let Some(piece) = self.tokens.peek() {
            let start = piece.span.start;

            let t = match &piece.token {
                Token::Let => self.parse_let(),
                Token::If => self.parse_if(),
                Token::While => self.parse_while(),
                Token::Fn => self.parse_fn(),
                Token::Return => self.parse_return(),

                Token::Ident(_) => {
                    let mut temp = self.tokens.clone();

                    temp.next();

                    if temp.peek().unwrap().token == Token::Assign {
                        self.parse_assign()
                    } else {
                        self.parse_expressions_statement()
                    }
                }

                Token::Eof => None,

                t => panic!("NOT CORRECT: {:?}", t),
            };

            let end = self.tokens.peek().unwrap().span.start-1;

            Some(ParsedPiece { statement: t.unwrap(), span: Span { start, end } })
        } else {
            None
        }
    }

    fn parse_expression(&mut self) -> Expression {
        let mut left = self.parse_term();
        loop {
            let op = if let Some(piece) = self.tokens.peek() {
                match piece.token {
                    Token::Lt => BinOp::Lt,
                    Token::Lte => BinOp::Lte,
                    Token::Gt => BinOp::Gt,
                    Token::Gte => BinOp::Gte,
                    Token::Eq => BinOp::Eq,
                    Token::Neq => BinOp::Neq,
                    _ => break,
                }
            } else {
                break;
            };
            self.tokens.next();
            let right = self.parse_term();
            left = Expression::Binary(op, Box::new(left), Box::new(right));
        }

        left
    }

    fn parse_term(&mut self) -> Expression {
        let mut left = self.parse_factor();
        loop {
            let op = match self.tokens.peek().unwrap().token {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.tokens.next();
            let right = self.parse_factor();
            left = Expression::Binary(op, Box::new(left), Box::new(right));
        }
        left
    }

    fn parse_factor(&mut self) -> Expression {
        let mut left = self.parse_primary();
        while self.tokens.peek().unwrap().token == Token::Star {
            self.tokens.next();
            let right = self.parse_primary();
            left = Expression::Binary(BinOp::Mul, Box::new(left), Box::new(right));
        }
        left
    }

    fn parse_primary(&mut self) -> Expression {
        match self.tokens.next().unwrap().token {
            Token::IntLit(n) => Expression::IntLit(n),
            Token::Ident(name) => {
                if self.tokens.peek().unwrap().token == Token::LParen {
                    self.tokens.next();
                    let mut args = vec![];
                    if self.tokens.peek().unwrap().token != Token::RParen {
                        args.push(self.parse_expression());
                        while self.tokens.peek().unwrap().token == Token::Comma {
                            self.tokens.next();
                            args.push(self.parse_expression());
                        }
                    }
                    self.expect(Token::RParen);
                    Expression::Call(name, args)
                } else {
                    Expression::Ident(name)
                }
            }
            Token::LParen => {
                let e = self.parse_expression();
                self.expect(Token::RParen);
                e
            }
            t => panic!("unexpected token in expression: {:?}", t),
        }
    }

    fn parse_let(&mut self) -> Option<Statement> {
        self.expect(Token::Let);
        let name = match self.tokens.next().unwrap().token {
            Token::Ident(n) => n,
            t => panic!("expected ident, got {:?}", t),
        };
        self.expect(Token::Assign);
        let value: Expression = self.parse_expression();
        self.expect(Token::Semi);

        Some(Statement::Let(name, value))
    }

    fn parse_if(&mut self) -> Option<Statement> {
        self.expect(Token::If);
        self.expect(Token::LParen);

        let expr = self.parse_expression();

        self.expect(Token::RParen);
        self.expect(Token::LBrace);

        let mut if_statement = vec![];

        while self.tokens.peek().unwrap().token != Token::RBrace {
            if_statement.push(self.parse_statement().unwrap());
        }

        let mut else_statement = None;

        self.tokens.next();

        if self.tokens.peek().unwrap().token == Token::Else {
            self.tokens.next();
            self.expect(Token::LBrace);
            else_statement = Some(vec![]);

            while self.tokens.peek().unwrap().token != Token::RBrace {
                else_statement
                    .as_mut()
                    .map(|v| v.push(self.parse_statement().unwrap()));
            }
        }

        self.expect(Token::RBrace);

        Some(Statement::If(expr, if_statement, else_statement))
    }

    fn parse_while(&mut self) -> Option<Statement> {
        self.expect(Token::While);
        self.expect(Token::LParen);

        let condition = self.parse_expression();

        self.expect(Token::RParen);
        self.expect(Token::LBrace);

        let mut statements = vec![];

        while self.tokens.peek().unwrap().token != Token::RBrace {
            statements.push(self.parse_statement().unwrap());
        }

        self.expect(Token::RBrace);

        Some(Statement::While(condition, statements))
    }

    fn parse_fn(&mut self) -> Option<Statement> {
        self.expect(Token::Fn);

        let name = match self.tokens.next().unwrap().token {
            Token::Ident(t) => t,
            t => panic!("expected identifier, got {:?}", t),
        };

        self.expect(Token::LParen);

        let mut params = vec![];

        while self.tokens.peek().unwrap().token != Token::RParen {
            params.push(match self.tokens.next().unwrap().token {
                Token::Ident(t) => t,
                t => panic!("expected identifier, got {:?}", t),
            });

            if self.tokens.peek().unwrap().token == Token::Comma {
                self.tokens.next();
            }
        }

        self.expect(Token::RParen);
        self.expect(Token::LBrace);

        let mut statements = vec![];

        while self.tokens.peek().unwrap().token != Token::RBrace {
            statements.push(self.parse_statement().unwrap());
        }

        self.expect(Token::RBrace);

        Some(Statement::FnDeclare(name, params, statements))
    }

    fn parse_return(&mut self) -> Option<Statement> {
        self.expect(Token::Return);
        let value = self.parse_expression();
        self.expect(Token::Semi);
        Some(Statement::Return(value))
    }

    fn parse_assign(&mut self) -> Option<Statement> {
        // let name = match name {
        //     Token::Ident(t) => t,
        //     t => panic!("texpected identifier, got {:?}", t)
        // };

        self.tokens.next();

        self.expect(Token::Assign);

        let name = match &self.tokens.peek().unwrap().token {
            Token::Ident(t) => t,
            t => panic!("texpected identifier, got {:?}", t),
        }
        .clone();

        let expr = self.parse_expression();

        self.expect(Token::Semi);

        Some(Statement::Assign(name, expr))
    }

    fn parse_expressions_statement(&mut self) -> Option<Statement> {
        let expr = self.parse_expression();
        self.expect(Token::Semi);
        Some(Statement::ExpressionStatement(expr))
    }
}