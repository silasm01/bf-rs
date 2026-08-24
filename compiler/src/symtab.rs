use std::collections::HashMap;

use crate::{Instruction, parser::{Expression, Statement}};

pub struct SymbolTable {
    pub statements: Vec<Statement>,
    pub codegen: Vec<Instruction>,
    pub offsets: HashMap<String, usize>,
    pub current: usize,
    pub highwater: usize,
    pub raw_prog: String,
    pub top_stack: usize,
}

impl SymbolTable {
    fn declare(&mut self, name: String) {
        self.offsets.insert(name, self.current);
        self.current += 1;
        self.highwater = self.current.max(self.highwater);
    }

    pub fn symtab(&mut self) {
        self.statements
            .clone()
            .iter_mut()
            .for_each(|statement| self.offset_statement(statement.clone()));
    }

    fn offset_statement(&mut self, statement: Statement) {
        match statement {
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
            },
            Expression::Call(_, expressions) => {
                expressions.iter().for_each(|expression| self.offset_expression(expression.clone()));
            },
            Expression::Block(statements) => {
                let t = self.current.clone();

                statements
                    .iter()
                    .for_each(|statement| self.offset_statement(statement.clone()));
                
                self.current = t;
            },
        }
    }
}
