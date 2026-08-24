use crate::{
    Instruction, parser::{BinOp, Expression, Statement}, symtab::SymbolTable,
};

impl SymbolTable {
    pub fn codegen(&mut self) {
        for statement in self.statements.clone().into_iter() {
            let v = &mut self.emit_stmt(statement);
            self.codegen.append(v);
        }
    }

    fn emit_stmt(&mut self, statement: Statement) -> Vec<Instruction> {
        match statement {
            Statement::FnDeclare(_, _, _) => panic!(),
            Statement::Let(name, expression) => {
                let mut t = vec![];

                t.append(&mut self.emit_expr(expression));
                t.push(Instruction::Store(*self.offsets.get(&name).unwrap()));
                t
            }
            Statement::Assign(name, expression) => {
                let mut t = vec![];

                t.append(&mut self.emit_expr(expression));
                t.push(Instruction::Store(*self.offsets.get(&name).unwrap()));
                t
            }
            Statement::If(expression, statements, statements1) => vec![Instruction::If {
                cond: self.emit_expr(expression),
                then_branch: {
                    let mut v = vec![];
                    statements
                        .iter()
                        .for_each(|statement| v.append(&mut self.emit_stmt(statement.clone())));
                    v
                },
                else_branch: {
                    let mut v = vec![];
                    statements1
                        .unwrap_or(vec![])
                        .iter()
                        .for_each(|statement| v.append(&mut self.emit_stmt(statement.clone())));
                    v
                },
            }],
            Statement::While(expression, statements) => {
                vec![Instruction::While {
                    cond: self.emit_expr(expression),
                    body: {
                        let mut v = vec![];
                        statements
                            .iter()
                            .for_each(|statement| v.append(&mut self.emit_stmt(statement.clone())));
                        v
                    },
                }]
            }
            Statement::ExpressionStatement(expression) => {
                let mut v = vec![];

                v.append(&mut self.emit_expr(expression));

                v.push(Instruction::Pop);

                v
            }
            Statement::Return(expression) => self.emit_expr(expression),
        }
    }

    fn emit_expr(&mut self, expression: Expression) -> Vec<Instruction> {
        match expression {
            Expression::IntLit(n) => vec![Instruction::Push(
                (n.clone()).try_into().expect("Too large number"),
            )],
            Expression::Ident(name) => vec![Instruction::Load(*self.offsets.get(&name).unwrap())],
            Expression::Binary(bin_op, expression, expression1) => {
                let mut v = vec![];

                v.append(&mut self.emit_expr(*expression));
                v.append(&mut self.emit_expr(*expression1));

                v.push(self.binop_to_instruction(&bin_op));

                v
            }
            Expression::Call(name, expressions) => match name.as_str() {
                "print" => {
                    let mut v = vec![];
                    expressions
                        .iter()
                        .for_each(|expression| v.append(&mut self.emit_expr(expression.clone())));

                    v.push(Instruction::Print);

                    v
                }
                "input" => {
                    vec![Instruction::Input]
                }

                _ => panic!("Unknown function"),
            },
            Expression::Block(statements) => {
                let mut v = vec![];

                statements.iter().for_each(|statement| v.append(&mut self.emit_stmt(statement.clone())));
            
                v
            },
        }
    }

    fn binop_to_instruction(&self, op: &BinOp) -> Instruction {
        match op {
            BinOp::Add => Instruction::Add,
            BinOp::Sub => Instruction::Sub,
            BinOp::Mul => Instruction::Mul,
            BinOp::Gt => Instruction::Gt,
            BinOp::Gte => Instruction::Gte,
            BinOp::Lt => Instruction::Lt,
            BinOp::Lte => Instruction::Lte,
            BinOp::Eq => Instruction::Eq,
            BinOp::Neq => Instruction::Neq,
        }
    }
}
