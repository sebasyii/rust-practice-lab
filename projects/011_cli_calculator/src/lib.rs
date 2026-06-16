use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalculatorError {
    WrongArgCount,
    BadNumber,
    BadOperator,
    DivideByZero,
}

impl fmt::Display for CalculatorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for CalculatorError {}

pub fn parse_expression(_args: &[&str]) -> Result<(i64, Operator, i64), CalculatorError> {
    todo!("parse left operand, operator, and right operand")
}

pub fn calculate(_left: i64, _operator: Operator, _right: i64) -> Result<i64, CalculatorError> {
    todo!("calculate the parsed expression")
}
