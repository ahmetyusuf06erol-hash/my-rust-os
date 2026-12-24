#[derive(Copy, Clone, PartialEq, Eq)]
pub enum CalcOp {
    None,
    Add,
    Sub,
    Mul,
    Div,
}

pub struct Calculator {
    pub acc: i64,
    pub cur: i64,
    pub op: CalcOp,
}

impl Calculator {
    pub const fn new() -> Self {
        Calculator {
            acc: 0,
            cur: 0,
            op: CalcOp::None,
        }
    }

    pub fn push_digit(&mut self, d: u8) {
        self.cur = self.cur * 10 + d as i64;
    }

    pub fn set_op(&mut self, op: CalcOp) {
        if self.op != CalcOp::None {
            self.eval();
        } else {
            self.acc = self.cur;
            self.cur = 0;
        }
        self.op = op;
    }

    pub fn eval(&mut self) -> i64 {
        match self.op {
            CalcOp::Add => self.acc += self.cur,
            CalcOp::Sub => self.acc -= self.cur,
            CalcOp::Mul => self.acc *= self.cur,
            CalcOp::Div => {
                if self.cur != 0 {
                    self.acc /= self.cur;
                }
            }
            CalcOp::None => {}
        }
        self.cur = 0;
        self.acc
    }

    pub fn clear(&mut self) {
        self.acc = 0;
        self.cur = 0;
        self.op = CalcOp::None;
    }
}
