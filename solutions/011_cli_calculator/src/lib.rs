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
        match self {
            Self::WrongArgCount => write!(formatter, "expected: <left> <op> <right>"),
            Self::BadNumber => write!(formatter, "number could not be parsed"),
            Self::BadOperator => write!(formatter, "operator must be +, -, *, or /"),
            Self::DivideByZero => write!(formatter, "cannot divide by zero"),
        }
    }
}

impl Error for CalculatorError {}

pub fn parse_expression(args: &[&str]) -> Result<(i64, Operator, i64), CalculatorError> {
    if args.len() != 3 {
        return Err(CalculatorError::WrongArgCount);
    }

    let left = args[0]
        .parse::<i64>()
        .map_err(|_| CalculatorError::BadNumber)?;
    let operator = match args[1] {
        "+" => Operator::Add,
        "-" => Operator::Subtract,
        "*" | "x" => Operator::Multiply,
        "/" => Operator::Divide,
        _ => return Err(CalculatorError::BadOperator),
    };
    let right = args[2]
        .parse::<i64>()
        .map_err(|_| CalculatorError::BadNumber)?;

    Ok((left, operator, right))
}

pub fn calculate(
    left: i64,
    operator: Operator,
    right: i64,
) -> Result<i64, CalculatorError> {
    match operator {
        Operator::Add => Ok(left + right),
        Operator::Subtract => Ok(left - right),
        Operator::Multiply => Ok(left * right),
        Operator::Divide if right == 0 => Err(CalculatorError::DivideByZero),
        Operator::Divide => Ok(left / right),
    }
}
