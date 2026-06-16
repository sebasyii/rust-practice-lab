#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankAccount {
    _owner: String,
    _balance_cents: u64,
}

impl BankAccount {
    pub fn new(_owner: impl Into<String>) -> Self {
        todo!("create an empty account for the owner")
    }

    pub fn owner(&self) -> &str {
        todo!("return the account owner")
    }

    pub fn balance(&self) -> u64 {
        todo!("return the balance in cents")
    }

    pub fn deposit(&mut self, _cents: u64) {
        todo!("increase the balance")
    }

    pub fn withdraw(&mut self, _cents: u64) -> bool {
        todo!("withdraw when sufficient funds are available")
    }
}
