/// The player's money, in pesos.
/// Pure game logic: no rendering or input code lives here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wallet {
    pesos: u32,
}

impl Wallet {
    /// An empty wallet.
    pub fn new() -> Self {
        Wallet { pesos: 0 }
    }

    pub fn balance(self) -> u32 {
        self.pesos
    }

    /// Adds money. The balance stops at the largest possible number instead of overflowing.
    pub fn earn(&mut self, amount: u32) {
        self.pesos = self.pesos.saturating_add(amount);
    }

    /// Takes money out. Returns false, and changes nothing, if there is not enough.
    // Temporary allow: there is nothing to buy yet.
    #[allow(dead_code)]
    pub fn spend(&mut self, amount: u32) -> bool {
        match self.pesos.checked_sub(amount) {
            Some(rest) => {
                self.pesos = rest;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_wallet_is_empty() {
        assert_eq!(Wallet::new().balance(), 0);
    }

    #[test]
    fn earning_and_spending_updates_the_balance() {
        let mut wallet = Wallet::new();
        wallet.earn(500);
        assert!(wallet.spend(200));
        assert_eq!(wallet.balance(), 300);
    }

    #[test]
    fn spending_everything_is_allowed() {
        let mut wallet = Wallet::new();
        wallet.earn(100);
        assert!(wallet.spend(100));
        assert_eq!(wallet.balance(), 0);
    }

    #[test]
    fn overspending_fails_and_changes_nothing() {
        let mut wallet = Wallet::new();
        wallet.earn(100);
        assert!(!wallet.spend(101));
        assert_eq!(wallet.balance(), 100);
    }

    #[test]
    fn the_balance_never_overflows() {
        let mut wallet = Wallet::new();
        wallet.earn(u32::MAX);
        wallet.earn(1);
        assert_eq!(wallet.balance(), u32::MAX);
    }
}
