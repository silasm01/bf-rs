use crate::Instruction;

pub struct MacroState {
    pub codegen: Vec<Instruction>,
    pub raw_prog: String,
    pub highwater: usize,
    pub top_stack: usize
}

impl MacroState {
    pub fn run(&mut self) {
        let t = self.macro_setup();
        self.raw_prog.push_str(&t);

        let y = &self.macro_instructions(self.codegen.clone());

        self.raw_prog.push_str(y);
    }

    fn macro_instructions(&mut self, instructions: Vec<Instruction>) -> String {
        let mut f = "".to_string();

        for instruction in instructions.into_iter() {
            let t = match instruction {
                Instruction::Push(n) => self.macro_push(n),
                Instruction::Pop => self.macro_pop(),
                Instruction::Dup => self.macro_dup(),
                Instruction::Load(n) => self.macro_load(n),
                Instruction::Store(n) => self.macro_store(n),
                Instruction::Add => self.macro_add(),
                Instruction::Sub => self.macro_sub(),
                Instruction::Mul => self.macro_mul(),
                Instruction::If {
                    cond,
                    then_branch,
                    else_branch,
                } => self.macro_if(cond, then_branch, else_branch),
                Instruction::While { cond, body } => self.macro_while(cond, body),
                Instruction::Gt => self.macro_gt(),
                Instruction::Gte => self.macro_gte(),
                Instruction::Lt => self.macro_lt(),
                Instruction::Lte => self.macro_lte(),
                Instruction::Eq => self.macro_eq(),
                Instruction::Neq => self.macro_neq(),
                Instruction::Print => self.macro_print(),
                Instruction::Input => todo!(),
            };

            f.push_str(&t);
        }

        f
    }

    fn macro_setup(&self) -> String {
        ">".repeat(self.highwater - 1)
    }

    fn macro_while(&mut self, condition: Vec<Instruction>, body: Vec<Instruction>) -> String {
        let mut t = self.macro_instructions(condition.clone());

        t.push_str("[-<");

        self.top_stack -= 1;

        t.push_str(&self.macro_instructions(body));

        t.push_str(&self.macro_instructions(condition));

        t.push_str("]");

        t
    }

    fn macro_eq(&mut self) -> String {
        self.top_stack -= 1;

        "[-<->]< [>-<[-]]>+[-<+>]<".to_string()
    }

    fn macro_neq(&mut self) -> String {
        self.top_stack -= 1;

        "[-<->]< [->+<]>[[-]<+>]<".to_string()
    }

    fn macro_gt(&mut self) -> String {
        self.top_stack -= 1;

        //"<>>>>+ [[-]<<<<->-[->+>+<<]>[-<+>]>[[-]>+<]  >]".to_string()
        // "< [->>+>+<<<]>>>[[-]>+<]<[-<<+>>]<[->+>+<<]>>[[-]>+<]<[-<+>]>> [-<+<+>>]<[[-]<->]<[->>+<<] >> [- <<<< -[[->>+>+<<<]>> > [[-]>+<]<<<] >>[-<<+>>]< -[[->+>+<<]>> [[-]>+<]<<] >[-<+>] >>[-<+<+>>]<[<->[-]]<[->>+<<]>>] <<<[-]<[[-]>+<]>[-<+>]<".to_string()
        //"< [->>+>+<<<]>>>[[-]>+<]<[-<<+>>]<< >[->+>+<<]>>[[-]>+<]<[-<+>]< >>> [-<+<+>>]<[[-]<->]<[->>+<<]       >> [- <<<< -[[->>+>+<<<]>>  > [[-]>+<]<<<] >>[-<<+>>]<< >-[[->+>+<<]>> [[-]>+<]<<] >[-<+>]<  >>>[-<+<+>>]<[<->[-]]<[->>+<<]>>] <<<[-]<[[-]>+<]>[-<+>]<".to_string()
        "<+>+>>>+ [- <<<< -[[->>+>+<<<]>>  > [[-]>+<]<<<] >>[-<<+>>]<< >-[[->+>+<<]>> [[-]>+<]<<] >[-<+>]<  >>>[-<+<+>>]<[<->[-]]<[->>+<<]>>] <<<[-]<[[-]>+<]>[-<+>]<".to_string()
    }

    fn macro_gte(&mut self) -> String {
        self.top_stack -= 1;

        "<+>+>>>+ [- <<<< -[[->>+>+<<<]>> > [[-]>+<]<<<] >>[-<<+>>]< -[[->+>+<<]>> [[-]>+<]<<] >[-<+>] >>[-<+<+>>]<[<->[-]]<[->>+<<]>>] <<+<[[-]>-<]<[-]>>[-<<+>>]<<".to_string()
    }

    fn macro_lt(&mut self) -> String {
        self.top_stack -= 1;

        "<+>+>>>+ [- <<<< -[[->>+>+<<<]>> > [[-]>+<]<<<] >>[-<<+>>]< -[[->+>+<<]>> [[-]>+<]<<] >[-<+>] >>[-<+<+>>]<[<->[-]]<[->>+<<]>>] <<<<[-]>[[-]>+<]>[-<<+>>]<<".to_string()
    }

    fn macro_lte(&mut self) -> String {
        self.top_stack -= 1;

        "<+>+>>>+ [- <<<< -[[->>+>+<<<]>> > [[-]>+<]<<<] >>[-<<+>>]< -[[->+>+<<]>> [[-]>+<]<<] >[-<+>] >>[-<+<+>>]<[<->[-]]<[->>+<<]>>] <<+<[-]<[[-]>>-<<]>>[-<<+>>]<<".to_string()
    }

    fn macro_push(&mut self, n: u8) -> String {
        let mut t = ">".to_string();
        self.top_stack += 1;
        // let mut t = String::new();
        t.push_str(&"+".repeat(n as usize));
        t
    }

    fn macro_pop(&mut self) -> String {
        self.top_stack -= 1;
        "[-]<".to_string()
    }

    fn macro_store(&mut self, n: usize) -> String {
        let mut t = "<".repeat(self.highwater - n + self.top_stack - 1);

        t.push_str("[-]");

        t.push_str(&">".repeat(self.highwater - n + self.top_stack - 1));

        t.push_str("[");

        t.push_str("-");

        t.push_str(&"<".repeat(self.highwater - n + self.top_stack - 1));

        t.push_str("+");

        t.push_str(&">".repeat(self.highwater - n + self.top_stack - 1));

        t.push_str("]");

        t.push_str("<");

        self.top_stack -= 1;

        t
    }

    fn macro_load(&mut self, n: usize) -> String {
        let mut t = "<".repeat(self.highwater - n + self.top_stack - 1);

        t.push_str("[");

        t.push_str("-");

        t.push_str(&">".repeat(self.highwater - n + self.top_stack));

        t.push_str("+");

        t.push_str(&"<".repeat(self.highwater - n + self.top_stack));

        t.push_str("]");

        t.push_str(&">".repeat(self.highwater - n + self.top_stack));

        self.top_stack += 1;

        t.push_str(&self.macro_dup());

        self.top_stack += 2;

        t.push_str(&self.macro_store(n));

        t.push_str("[-<+>]<");

        self.top_stack -= 1;

        t
    }

    fn macro_dup(&mut self) -> String {
        // self.top_stack += 2;
        "[->+>+<<]>>".to_string()
    }

    fn macro_mul(&mut self) -> String {
        let mut t = "<[->".to_string();

        t.push_str(&self.macro_dup());

        t.push_str("<[-<+>]<<]>[-]>>[-<<<+>>>]<<<");

        self.top_stack -= 1;

        t
    }

    fn macro_add(&mut self) -> String {
        self.top_stack -= 1;
        "[-<+>]<".to_string()
    }

    fn macro_sub(&mut self) -> String {
        self.top_stack -= 1;
        "[-<->]<".to_string()
    }

    fn macro_print(&mut self) -> String {
        String::from(".")
    }

    fn macro_if(
        &mut self,
        condition: Vec<Instruction>,
        then_branch: Vec<Instruction>,
        else_branch: Vec<Instruction>,
    ) -> String {
        let mut t = "".to_string();

        t.push_str(&self.macro_instructions(condition));

        // t.push_str("[>-<[-]]>+[-<+>]<");

        t.push_str("[");

        t.push_str(&self.macro_instructions(then_branch));

        t.push_str("[->+<]]>[-<+>]<-[");

        t.push_str(&self.macro_instructions(else_branch));

        t.push_str("+]<");

        self.top_stack -= 1;

        t
    }
}
