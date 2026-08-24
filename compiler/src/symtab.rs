use std::collections::HashMap;

use crate::{
    codegen::CodegenState,
    CompilerState,
    inliner::InlinedPiece,
    parser::{Expression, Statement},
};

pub struct SymbolState {
    pub inlined: Vec<InlinedPiece>,
    pub offsets: HashMap<String, usize>,
    pub current: usize,
    pub highwater: usize,
}

impl SymbolState {
    pub fn next(&self) -> CompilerState {
        CompilerState::Codegen(CodegenState {
            statements: self.inlined.clone(),
            offsets: self.offsets.clone(),
            codegen: vec![],
            highwater: self.highwater
        })
    }

    fn declare(&mut self, name: String) {
        self.offsets.insert(name, self.current);
        self.current += 1;
        self.highwater = self.current.max(self.highwater);
    }

    pub fn run(&mut self) {
        self.inlined
            .clone()
            .iter_mut()
            .for_each(|statement| self.offset_statement(statement.clone()));
    }

    fn offset_statement(&mut self, statement: InlinedPiece) {
        match statement.statement {
            Statement::FnDeclare(_, _, _) => panic!(),
            Statement::Let(name, expression) => {
                self.declare(name);
                self.offset_expression(expression);
            }
            Statement::Assign(_, expression) => self.offset_expression(expression),
            Statement::If(expression, statements, statements1) => {
                self.offset_expression(expression);
                statements
                    .iter()
                    .for_each(|statement| self.offset_statement(statement.clone()));
                statements1
                    .unwrap_or(vec![])
                    .iter()
                    .for_each(|statement| self.offset_statement(statement.clone()));
            }
            Statement::While(expression, statements) => {
                self.offset_expression(expression);
                statements
                    .iter()
                    .for_each(|statement| self.offset_statement(statement.clone()));
            }
            Statement::ExpressionStatement(expression) => self.offset_expression(expression),
            Statement::Return(expression) => self.offset_expression(expression),
        };
    }

    fn offset_expression(&mut self, expression: Expression) {
        match expression {
            Expression::IntLit(_) => (),
            Expression::Ident(_) => (),
            Expression::Binary(_, expression, expression1) => {
                self.offset_expression(*expression);
                self.offset_expression(*expression1);
            }
            Expression::Call(_, expressions) => {
                expressions
                    .iter()
                    .for_each(|expression| self.offset_expression(expression.clone()));
            }
            Expression::Block(statements) => {
                let t = self.current.clone();

                statements
                    .iter()
                    .for_each(|statement| self.offset_statement(statement.clone()));

                self.current = t;
            }
        }
    }
}