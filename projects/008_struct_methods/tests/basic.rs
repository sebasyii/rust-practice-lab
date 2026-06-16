use p008_struct_methods::BankAccount;

#[test]
fn starts_empty_and_exposes_owner() {
    let account = BankAccount::new("Ada");
    assert_eq!(account.owner(), "Ada");
    assert_eq!(account.balance(), 0);
}

#[test]
fn handles_deposits_and_withdrawals() {
    let mut account = BankAccount::new("Grace");
    account.deposit(500);
    assert!(account.withdraw(125));
    assert_eq!(account.balance(), 375);
    assert!(!account.withdraw(1000));
    assert_eq!(account.balance(), 375);
}
