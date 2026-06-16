use p011_cli_calculator::{calculate, parse_expression, CalculatorError, Operator};

#[test]
fn parses_and_calculates() {
    let (left, operator, right) = parse_expression(&["8", "*", "7"]).expect("valid expression");
    assert_eq!((left, operator, right), (8, Operator::Multiply, 7));
    assert_eq!(calculate(left, operator, right), Ok(56));
}

#[test]
fn reports_bad_input() {
    assert_eq!(
        parse_expression(&["1", "+"]),
        Err(CalculatorError::WrongArgCount)
    );
    assert_eq!(
        parse_expression(&["one", "+", "2"]),
        Err(CalculatorError::BadNumber)
    );
    assert_eq!(
        parse_expression(&["1", "%", "2"]),
        Err(CalculatorError::BadOperator)
    );
    assert_eq!(
        calculate(1, Operator::Divide, 0),
        Err(CalculatorError::DivideByZero)
    );
}
