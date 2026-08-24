use std::{collections::HashMap, iter::zip, mem::discriminant};

use crate::{
    CompilerState, parser::{
        Expression::{self, Call}, ParsedPiece, Statement::{self},
    }, symtab::SymbolState,
};

const BUILTINS: [&str; 2] = ["print", "input"];

pub type InlinedPiece = ParsedPiece;

pub struct InlinerState {
    pub parsed: Vec<ParsedPiece>,
    pub functions: Vec<Statement>,
    pub inlined_statements: Vec<InlinedPiece>,
    pub counter: usize,
    pub renamed_locals: HashMap<String, String>
}

impl InlinerState {
    pub fn next(&mut self) -> CompilerState {
        CompilerState::Symtab(SymbolState {
            inlined: self.inlined_statements.clone(),
            offsets: HashMap::new(),
            current: 0,
            highwater: 0,
        })
    }

    pub fn run(&mut self) {
        let mut statements = self.parsed.clone();
        for stmt in &mut statements {
            let t = self.inline_statement(stmt).unwrap();

            self.inlined_statements.push(t);
        }
    }

    pub fn inline_statement(&mut self, statement: &mut InlinedPiece) -> Option<InlinedPiece> {
        match statement.statement.clone() {
            Statement::Let(i, mut expression) => Some(InlinedPiece{statement: Statement::Let(
                i.clone(),
                self.inline_expression(&mut expression),
            ), span: statement.span.clone()}),
            Statement::Assign(i, mut expression) => Some(InlinedPiece{statement: Statement::Assign(
                i.clone(),
                self.inline_expression(&mut expression),
            ), span: statement.span.clone()}),
            Statement::If(mut expression, mut statements, statements1) => {
                let expr = self.inline_expression(&mut expression);
                let mut expr1 = vec![];
                let mut expr2 = Some(vec![]);

                statements
                    .iter_mut()
                    .for_each(|stmt| expr1.push(self.inline_statement(stmt).unwrap()));
                if let Some(mut stmts) = statements1 {
                    stmts.iter_mut().for_each(|stmt| {
                        expr2
                            .as_mut()
                            .unwrap()
                            .push(self.inline_statement(stmt).unwrap())
                    });
                };

                if expr2.clone().unwrap().is_empty() {
                    expr2 = None;
                }

                Some(InlinedPiece{statement: Statement::If(expr, expr1, expr2), span: statement.span.clone()})
            }
            Statement::While(mut expression, mut statements) => {
                let expr = self.inline_expression(&mut expression);
                let mut expr1 = vec![];
                statements
                    .iter_mut()
                    .for_each(|stmt| expr1.push(self.inline_statement(stmt).unwrap()));

                Some(InlinedPiece{statement: Statement::While(expr, expr1), span: statement.span.clone()})
            }
            Statement::ExpressionStatement(mut expression) => Some( InlinedPiece{ statement: Statement::ExpressionStatement(
                self.inline_expression(&mut expression),
            ), span: statement.span.clone() }),
            Statement::Return(mut expression) => {
                Some(InlinedPiece{ statement: Statement::Return(self.inline_expression(&mut expression)), span: statement.span.clone()})
            }
            Statement::FnDeclare(_, _, _) => panic!("No FnDeclares should be left"),
        }
    }

    pub fn inline_expression(&mut self, expres: &mut Expression) -> Expression {
        match expres {
            Expression::IntLit(i) => Expression::IntLit(i.clone()),
            Expression::Ident(i) => Expression::Ident(i.clone()),
            Expression::Binary(i, expression, expression1) => Expression::Binary(
                i.clone(),
                Box::new(self.inline_expression(expression)),
                Box::new(self.inline_expression(expression1)),
            ),
            Expression::Call(name, expressions) => {
                if !BUILTINS.contains(&name.as_str()) {
                    let func = self
                        .functions
                        .iter()
                        .find(|x| match x {
                            Statement::FnDeclare(name1, _, _) => {
                                if name == name1 {
                                    true
                                } else {
                                    false
                                }
                            }

                            _ => false,
                        })
                        .cloned();

                    Expression::Block(match func.unwrap() {
                        Statement::FnDeclare(_, params, i) => {
                            let mut statements = i.clone();
                            for (y, statement) in statements.clone().iter().enumerate() {
                                statements[y] = self.replace_statement(
                                    statement,
                                    params.clone(),
                                    expressions.clone(),
                                )
                            }
                            statements
                                .iter()
                                .map(|statement| self.rename_locals_statement(statement.clone()))
                                .collect()
                        }
                        _ => panic!(),
                    })
                } else {
                    Expression::Call(name.clone(), expressions.clone())
                }
            }
            Expression::Block(statements) => {
                let mut stmt = vec![];
                statements
                    .iter_mut()
                    .for_each(|stm| stmt.push(self.inline_statement(stm).unwrap()));

                Expression::Block(stmt)
            }
        }
    }

    pub fn replace_statement(
        &mut self,
        statement: &ParsedPiece,
        params: Vec<String>,
        values: Vec<Expression>,
    ) -> ParsedPiece {
        let wrapped = match &statement.statement {
            Statement::FnDeclare(_, _, _) => None,
            Statement::Let(i, expression) => Some(Statement::Let(
                i.clone(),
                self.replace_expression(&expression, params, values),
            )),
            Statement::Assign(i, expression) => Some(Statement::Assign(
                i.clone(),
                self.replace_expression(&expression, params, values),
            )),
            Statement::If(expression, statements, statements1) => Some(Statement::If(
                self.replace_expression(&expression, params.clone(), values.clone()),
                statements
                    .iter()
                    .map(|s| self.replace_statement(&s.clone(), params.clone(), values.clone()))
                    .collect(),
                Some(
                    statements1
                        .clone()
                        .unwrap_or(vec![])
                        .iter()
                        .map(|s| self.replace_statement(&s.clone(), params.clone(), values.clone()))
                        .collect(),
                ),
            )),
            Statement::While(expression, statements) => Some(Statement::While(
                self.replace_expression(&expression, params.clone(), values.clone()),
                statements
                    .iter()
                    .map(|s| self.replace_statement(&s.clone(), params.clone(), values.clone()))
                    .collect(),
            )),
            Statement::ExpressionStatement(expression) => Some(Statement::ExpressionStatement(
                self.replace_expression(&expression, params, values),
            )),
            Statement::Return(expression) => Some(Statement::Return(
                self.replace_expression(&expression, params, values),
            )),
        };

        if wrapped == None {
            statement.clone()
        } else {
            ParsedPiece { statement: wrapped.unwrap(), span: statement.span.clone() }
        }
    }

    pub fn replace_expression(
        &mut self,
        expression: &Expression,
        params: Vec<String>,
        values: Vec<Expression>,
    ) -> Expression {
        let wrapped: Option<Expression> = match expression {
            Expression::IntLit(_) => None,
            Expression::Ident(i) => {
                let mut result = None;
                zip(params, values).for_each(|(x, y)| {
                    if *i == x {
                        match y {
                            Expression::Ident(l) => {
                                result = Some(Expression::Ident(l))
                            }
                            Expression::IntLit(l) => result = Some(Expression::IntLit(l)),
                            Expression::Call(l, y) => result = Some(Expression::Call(l, y)),
                            t => panic!("{:?}", t),
                        }
                    }
                });

                if discriminant(&result.clone().unwrap_or(Expression::Ident(i.clone())))
                    == discriminant(&Expression::Call(String::new(), vec![]))
                {
                    result = Some(self.inline_expression(&mut result.clone().unwrap()))
                }

                result
            }
            Expression::Binary(bin_op, expression, expression1) => Some(Expression::Binary(
                bin_op.clone(),
                Box::new(self.replace_expression(expression, params.clone(), values.clone())),
                Box::new(self.replace_expression(expression1, params.clone(), values.clone())),
            )),
            Expression::Call(i, expressions) => Some(Call(
                i.to_string(),
                expressions
                    .iter()
                    .map(|f| self.replace_expression(f, params.clone(), values.clone()))
                    .collect(),
            )),
            Expression::Block(statements) => Some(Expression::Block(
                statements
                    .iter()
                    .map(|f| self.replace_statement(&f, params.clone(), values.clone()))
                    .collect(),
            )),
        };

        if wrapped == None {
            expression.clone()
        } else {
            wrapped.unwrap()
        }
    }

    fn rename_locals_statement(&mut self, statement: ParsedPiece) -> ParsedPiece {
        ParsedPiece { statement: match statement.statement {
            Statement::FnDeclare(_, _, _) => panic!(),
            Statement::Let(name, expression) => Statement::Let(
                {
                    let t = format!("__t{}", self.counter);
                    self.renamed_locals.insert(name, t.clone());
                    self.counter += 1;
                    t
                },
                self.rename_locals_expression(expression),
            ),
            Statement::Assign(name, expression) => Statement::Assign(
                {
                    let t = self.renamed_locals.get(&name);

                    t.unwrap_or(&name).to_string()
                },
                self.rename_locals_expression(expression),
            ),
            Statement::If(expression, statements, statements1) => Statement::If(
                self.rename_locals_expression(expression),
                statements
                    .iter()
                    .map(|statement| self.rename_locals_statement(statement.clone()))
                    .collect(),
                Some(
                    statements1
                        .unwrap_or(vec![])
                        .iter()
                        .map(|statement| self.rename_locals_statement(statement.clone()))
                        .collect(),
                ),
            ),
            Statement::While(expression, statements) => Statement::While(
                self.rename_locals_expression(expression),
                statements
                    .iter()
                    .map(|statement| self.rename_locals_statement(statement.clone()))
                    .collect(),
            ),
            Statement::ExpressionStatement(expression) => {
                Statement::ExpressionStatement(self.rename_locals_expression(expression))
            }
            Statement::Return(expression) => {
                Statement::Return(self.rename_locals_expression(expression))
            }
        }, span: statement.span }
    }

    fn rename_locals_expression(&mut self, expression: Expression) -> Expression {
        match expression {
            Expression::IntLit(i) => Expression::IntLit(i),
            Expression::Ident(name) => {
                Expression::Ident(self.renamed_locals.get(&name).unwrap_or(&name).to_string())
            }
            Expression::Binary(bin_op, expression, expression1) => Expression::Binary(
                bin_op,
                Box::new(self.rename_locals_expression(*expression)),
                Box::new(self.rename_locals_expression(*expression1)),
            ),
            Expression::Call(name, expressions) => Expression::Call(
                name,
                expressions
                    .iter()
                    .map(|expression| self.rename_locals_expression(expression.clone()))
                    .collect(),
            ),
            Expression::Block(statements) => Expression::Block(statements.iter().map(|statement| self.rename_locals_statement(statement.clone())).collect()),
        }
    }
}