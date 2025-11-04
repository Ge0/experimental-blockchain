use std::collections::HashMap;
struct Transaction {
    from: String,
    to: String,
    amount: u128,
}

type Ledger = HashMap<String, u128>;

fn apply_transaction(ledger: &mut Ledger, tx: &Transaction) -> Result<(), &'static str> {

    if tx.from == tx.to {
        return Err("from and to must differ.")
    }

    if let Some(balance_from) = ledger.get_mut(&tx.from) {
        if *balance_from < tx.amount {
            return Err("Insufficient amount.");
        }
        *balance_from -= tx.amount;

        if let Some(balance_to) = ledger.get_mut(&tx.to) {
            *balance_to += tx.amount
        } else {
            ledger.insert(tx.to.clone(), tx.amount);
        }

        Ok(())
    } else {
        Err("The address does not exist.")
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_transfert() {
        let mut ledger = Ledger::new();
        ledger.insert("Alice".to_string(), 100);
        ledger.insert("Bob".to_string(), 50);

        let tx = Transaction {
            from: "Alice".to_string(),
            to: "Bob".to_string(),
            amount: 22,
        };

        let result = apply_transaction(&mut ledger, &tx);

        assert!(result.is_ok());

        assert_eq!(ledger["Alice"], 78);
        assert_eq!(ledger["Bob"], 72);

    }

    #[test]
    fn insufficient_funds() {
        let mut ledger = Ledger::new();
        ledger.insert("Alice".to_string(), 100);
        ledger.insert("Bob".to_string(), 50);

        let tx = Transaction {
            from: "Alice".to_string(),
            to: "Bob".to_string(),
            amount: 122,
        };

        let result = apply_transaction(&mut ledger, &tx);

        assert!(result.is_err());
        assert_eq!(ledger["Alice"], 100);
        assert_eq!(ledger["Bob"], 50);
        assert_eq!(result.unwrap_err(), "Insufficient amount.");
    }

    #[test]
    fn from_to_same() {
        let mut ledger = Ledger::new();
        ledger.insert("Alice".to_string(), 100);

        let tx = Transaction {
            from: "Alice".to_string(),
            to: "Alice".to_string(),
            amount: 100,
        };

        let result = apply_transaction(&mut ledger, &tx);

        assert!(result.is_err());
        assert_eq!(ledger["Alice"], 100);
        assert_eq!(result.unwrap_err(), "from and to must differ.");
    }

    #[test]
    fn address_does_not_exist() {
        let mut ledger = Ledger::new();
        ledger.insert("Bob".to_string(), 100);

        let tx = Transaction {
            from: "Alice".to_string(),
            to: "Bob".to_string(),
            amount: 100,
        };

        let result = apply_transaction(&mut ledger, &tx);

        assert!(result.is_err());
        assert_eq!(ledger["Bob"], 100);
        assert_eq!(result.unwrap_err(), "The address does not exist.");
    }
}