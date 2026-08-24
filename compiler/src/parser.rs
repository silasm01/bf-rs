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

use crate::lexer::Token::{self};

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    FnDeclare(String, Vec<String>, Vec<Statement>),
    Let(String, Expression),
    Assign(String, Expression),
    If(Expression, Vec<Statement>, Option<Vec<Statement>>),
    While(Expression, Vec<Statement>),
    ExpressionStatement(Expression),
    Return(Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    IntLit(u32),
    Ident(String),
    Binary(BinOp, Box<Expression>, Box<Expression>),
    Call(String, Vec<Expression>),
    Block(Vec<Statement>)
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

pub struct Program<I: Iterator<Item = Token> + Clone> {
    pub tokens: Peekable<I>,
    pub functions: Vec<Statement>,
    pub statements: Vec<Statement>,
    pub inlined_statements: Vec<Statement>,
    pub counter: usize,
    pub renamed_locals: HashMap<String, String>,
}

impl<I: Iterator<Item = Token> + Clone> Program<I> {
    fn expect(&mut self, t: Token) {
        if *self.tokens.peek().unwrap() != t {
            panic!("expected {:?}, got {:?}", t, self.tokens.peek());
        }
        self.tokens.next();
    }

    pub fn parse(&mut self) {
        while self.tokens.peek().unwrap() != &Token::Eof {
            let t = self.parse_statement().unwrap().clone();
            // println!("Full statement: {:?}", t);

            if discriminant(&t) == discriminant(&Statement::FnDeclare(String::from(""), vec![], vec![])) {
                self.functions.push(t);
            } else {
                self.statements.push(t);
            }

        }

        // println!("Functions: {:?}", self.functions);
        // println!("Statements{:?}", self.statements);

    }

    fn parse_statement(&mut self) -> Option<Statement> {
        match self.tokens.peek() {
            None => return None,

            Some(Token::Let) => self.parse_let(),
            Some(Token::If) => self.parse_if(),
            Some(Token::While) => self.parse_while(),
            Some(Token::Fn) => self.parse_fn(),
            Some(Token::Return) => self.parse_return(),

            Some(Token::Ident(_)) => {
                // let t = self.tokens.next().unwrap();

                let mut temp = self.tokens.clone();

                temp.next();

                if temp.peek().unwrap() == &Token::Assign {
                    self.parse_assign()
                } else {
                    self.parse_expressions_statement()
                }
            },

            Some(Token::Eof) => None,

            t => panic!("NOT CORRECT: {:?}", t)
        }
    }

    fn parse_expression(&mut self) -> Expression {
        let mut left = self.parse_term();
        loop {
            let op = match self.tokens.peek() {
                Some(Token::Lt) => BinOp::Lt,
                Some(Token::Lte) => BinOp::Lte,
                Some(Token::Gt) => BinOp::Gt,
                Some(Token::Gte) => BinOp::Gte,
                Some(Token::Eq) => BinOp::Eq,
                Some(Token::Neq) => BinOp::Neq,
                _ => break,
            };
            self.tokens.next();
            let right = self.parse_term();
            left = Expression::Binary(op, Box::new(left), Box::new(right));
        }

        // println!("Left: {:?}", left);

        left
    }

    fn parse_term(&mut self) -> Expression {
        let mut left = self.parse_factor();
        loop {
            let op = match self.tokens.peek().unwrap() {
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
        while *self.tokens.peek().unwrap() == Token::Star {
            self.tokens.next();
            let right = self.parse_primary();
            left = Expression::Binary(BinOp::Mul, Box::new(left), Box::new(right));
        }
        left
    }

    fn parse_primary(&mut self) -> Expression {
        match self.tokens.next().unwrap() {
            Token::IntLit(n) => Expression::IntLit(n),
            Token::Ident(name) => {
                if *self.tokens.peek().unwrap() == Token::LParen {
                    self.tokens.next();
                    let mut args = vec![];
                    if *self.tokens.peek().unwrap() != Token::RParen {
                        args.push(self.parse_expression());
                        while *self.tokens.peek().unwrap() == Token::Comma {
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
        let name = match self.tokens.next().unwrap() {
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

        while *self.tokens.peek().unwrap() != Token::RBrace {
            if_statement.push(self.parse_statement().unwrap());
        }

        let mut else_statement = None;

        self.tokens.next();

        if *self.tokens.peek().unwrap() == Token::Else {
            self.tokens.next();
            self.expect(Token::LBrace);
            else_statement = Some(vec![]);

            while *self.tokens.peek().unwrap() != Token::RBrace {
                else_statement
                    .as_mut()
                    .map(|v| v.push(self.parse_statement().unwrap()));
            }
        }

        self.expect(Token::RBrace);

        // println!("Stat: {:?}", Statement::If(expr.clone(), if_statement.clone(), else_statement));

        Some(Statement::If(expr, if_statement, else_statement))
    }

    fn parse_while(&mut self) -> Option<Statement> {
        self.expect(Token::While);
        self.expect(Token::LParen);

        let condition = self.parse_expression();

        self.expect(Token::RParen);
        self.expect(Token::LBrace);

        let mut statements = vec![];

        while *self.tokens.peek().unwrap() != Token::RBrace {
            statements.push(self.parse_statement().unwrap());
        }

        self.expect(Token::RBrace);

        // println!("While: {:?}", Statement::While(condition.clone(), statements.clone()));

        Some(Statement::While(condition, statements))
    }

    fn parse_fn(&mut self) -> Option<Statement> {
        self.expect(Token::Fn);
        // println!("Peek:");


        let name = match self.tokens.next().unwrap() {
            Token::Ident(t) => t,
            t => panic!("expected identifier, got {:?}", t)
        };
        // println!("Peek:");

        self.expect(Token::LParen);

        let mut params = vec![];

        while *self.tokens.peek().unwrap() != Token::RParen {
            // println!("Peek: {:?}", self.tokens.peek());

            params.push(match self.tokens.next().unwrap() {
                Token::Ident(t) => t,
                t => panic!("expected identifier, got {:?}", t)
            });

            if *self.tokens.peek().unwrap() == Token::Comma {
                self.tokens.next();
            }
        }

        self.expect(Token::RParen);
        self.expect(Token::LBrace);

        let mut statements = vec![];

        while *self.tokens.peek().unwrap() != Token::RBrace {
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

        let name = match self.tokens.peek().unwrap() {
            Token::Ident(t) => t,
            t => panic!("texpected identifier, got {:?}", t)
        }.clone();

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
