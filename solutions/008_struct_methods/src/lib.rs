#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankAccount {
    owner: String,
    balance_cents: u64,
}

impl BankAccount {
    pub fn new(owner: impl Into<String>) -> Self {
        Self {
            owner: owner.into(),
            balance_cents: 0,
        }
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn balance(&self) -> u64 {
        self.balance_cents
    }

    pub fn deposit(&mut self, cents: u64) {
        self.balance_cents = self.balance_cents.saturating_add(cents);
    }

    pub fn withdraw(&mut self, cents: u64) -> bool {
        if cents > self.balance_cents {
            return false;
        }

        self.balance_cents -= cents;
        true
    }
}
