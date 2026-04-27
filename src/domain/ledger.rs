use crate::loader;

pub use crate::loader::amount::Amount;
pub use crate::loader::transaction::{ClientId, TxId};

#[derive(Debug)]
pub enum LedgerError {
    Overflow,
    InvariantViolation(&'static str),
}

#[derive(Debug, PartialEq, Eq)]
enum RecordedKind {
    Deposit,
    Withdrawal,
}

#[derive(Debug, PartialEq, Eq)]
enum DisputeState {
    Clear,
    Disputed,
    ChargedBack,
}

#[derive(Debug, PartialEq, Eq)]
struct RecordedTransaction {
    client: ClientId,
    amount: Amount,
    kind: RecordedKind,
    dispute_state: DisputeState,
}

impl RecordedTransaction {
    fn deposit(client: ClientId, amount: Amount) -> Self {
        Self {
            client,
            amount,
            kind: RecordedKind::Deposit,
            dispute_state: DisputeState::Clear,
        }
    }

    fn withdrawal(client: ClientId, amount: Amount) -> Self {
        Self {
            client,
            amount,
            kind: RecordedKind::Withdrawal,
            dispute_state: DisputeState::Clear,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Deposit {
        client: ClientId,
        tx: TxId,
        amount: Amount,
    },
    Withdrawal {
        client: ClientId,
        tx: TxId,
        amount: Amount,
    },
    Dispute {
        client: ClientId,
        tx: TxId,
    },
    Resolve {
        client: ClientId,
        tx: TxId,
    },
    Chargeback {
        client: ClientId,
        tx: TxId,
    },
}

// AI auto-complete code
impl From<loader::transaction::Transaction> for Command {
    fn from(transaction: loader::transaction::Transaction) -> Self {
        match transaction.r#type {
            loader::transaction::TransactionType::Deposit => Command::Deposit {
                client: transaction.client_id,
                tx: transaction.tx_id,
                amount: transaction.amount,
            },
            loader::transaction::TransactionType::Withdrawal => Command::Withdrawal {
                client: transaction.client_id,
                tx: transaction.tx_id,
                amount: transaction.amount,
            },
            loader::transaction::TransactionType::Dispute => Command::Dispute {
                client: transaction.client_id,
                tx: transaction.tx_id,
            },
            loader::transaction::TransactionType::Resolve => Command::Resolve {
                client: transaction.client_id,
                tx: transaction.tx_id,
            },
            loader::transaction::TransactionType::Chargeback => Command::Chargeback {
                client: transaction.client_id,
                tx: transaction.tx_id,
            },
        }
    }
}

#[derive(Debug, Default)]
pub struct Ledger {
    accounts: std::collections::BTreeMap<ClientId, super::account::Account>,
    transactions: std::collections::HashMap<TxId, RecordedTransaction>,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, command: Command) -> Result<(), LedgerError> {
        match command {
            Command::Deposit { client, tx, amount } => self.apply_deposit(client, tx, amount),
            Command::Withdrawal { client, tx, amount } => self.apply_withdrawal(client, tx, amount),
            Command::Dispute { client, tx } => self.apply_dispute(client, tx),
            Command::Resolve { client, tx } => self.apply_resolve(client, tx),
            Command::Chargeback { client, tx } => self.apply_chargeback(client, tx),
        }
    }

    pub fn snapshots(&self) -> Result<Vec<super::account::AccountSnapshot>, LedgerError> {
        self.accounts
            .iter()
            .map(|(client, account)| account.snapshot(*client))
            .collect()
    }

    fn apply_deposit(
        &mut self,
        client: ClientId,
        tx: TxId,
        amount: Amount,
    ) -> Result<(), LedgerError> {
        if self.is_locked(client) || self.transactions.contains_key(&tx) {
            return Ok(());
        }

        self.account_mut(client).deposit(&amount)?;
        self.transactions
            .insert(tx, RecordedTransaction::deposit(client, amount));
        Ok(())
    }

    fn apply_withdrawal(
        &mut self,
        client: ClientId,
        tx: TxId,
        amount: Amount,
    ) -> Result<(), LedgerError> {
        if self.is_locked(client) || self.transactions.contains_key(&tx) {
            return Ok(());
        }

        if self.account_mut(client).withdraw(&amount)? {
            self.transactions
                .insert(tx, RecordedTransaction::withdrawal(client, amount));
        }

        Ok(())
    }

    fn apply_dispute(&mut self, client: ClientId, tx: TxId) -> Result<(), LedgerError> {
        if self.is_locked(client) {
            return Ok(());
        }

        let amount = {
            let Some(record) = self.transactions.get(&tx) else {
                return Ok(());
            };

            if record.client != client
                || !matches!(record.kind, RecordedKind::Deposit)
                || !matches!(record.dispute_state, DisputeState::Clear)
            {
                return Ok(());
            }

            record.amount.clone()
        };

        self.account_mut(client).hold(&amount)?;
        if let Some(record) = self.transactions.get_mut(&tx) {
            record.dispute_state = DisputeState::Disputed;
        }
        Ok(())
    }

    fn apply_resolve(&mut self, client: ClientId, tx: TxId) -> Result<(), LedgerError> {
        if self.is_locked(client) {
            return Ok(());
        }

        let amount = {
            let Some(record) = self.transactions.get(&tx) else {
                return Ok(());
            };

            if record.client != client
                || !matches!(record.kind, RecordedKind::Deposit)
                || !matches!(record.dispute_state, DisputeState::Disputed)
            {
                return Ok(());
            }

            record.amount.clone()
        };

        self.account_mut(client).release(&amount)?;
        if let Some(record) = self.transactions.get_mut(&tx) {
            record.dispute_state = DisputeState::Clear;
        }
        Ok(())
    }

    fn apply_chargeback(&mut self, client: ClientId, tx: TxId) -> Result<(), LedgerError> {
        if self.is_locked(client) {
            return Ok(());
        }

        let amount = {
            let Some(record) = self.transactions.get(&tx) else {
                return Ok(());
            };

            if record.client != client
                || !matches!(record.kind, RecordedKind::Deposit)
                || !matches!(record.dispute_state, DisputeState::Disputed)
            {
                return Ok(());
            }

            record.amount.clone()
        };

        self.account_mut(client).chargeback(&amount)?;
        if let Some(record) = self.transactions.get_mut(&tx) {
            record.dispute_state = DisputeState::ChargedBack;
        }
        Ok(())
    }

    fn account_mut(&mut self, client: ClientId) -> &mut super::account::Account {
        self.accounts.entry(client).or_default()
    }

    fn is_locked(&self, client: ClientId) -> bool {
        self.accounts
            .get(&client)
            .map(super::account::Account::is_locked)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::ledger::{Amount, Command};

    #[test]
    fn ignores_insufficient_withdrawals_and_duplicate_transaction_ids() {
        let mut ledger = super::Ledger::new();
        let one = Amount(Some(10000));
        let two = Amount(Some(20000));
        let first_deposit = Command::Deposit {
            client: 7,
            tx: 1,
            amount: one.clone(),
        };
        let duplicate_deposit = Command::Deposit {
            client: 7,
            tx: 1,
            amount: two.clone(),
        };
        let withdrawal = Command::Withdrawal {
            client: 7,
            tx: 2,
            amount: two.clone(),
        };

        ledger.apply(first_deposit).expect("deposit should succeed");
        ledger
            .apply(duplicate_deposit)
            .expect("duplicate transaction should be ignored");
        ledger
            .apply(withdrawal)
            .expect("withdrawal should be processed");

        let snapshot = ledger
            .snapshots()
            .expect("snapshots should be computed")
            .pop()
            .expect("client snapshot should exist");

        assert_eq!(snapshot.available, Amount(Some(10000)));
        assert_eq!(snapshot.total, Amount(Some(10000)));
    }

    #[test]
    fn only_deposits_can_be_disputed() {
        let mut ledger = super::Ledger::new();
        let amount = Amount(Some(50000));
        let deposit = Command::Deposit {
            client: 1,
            tx: 1,
            amount: amount.clone(),
        };
        let withdrawal = Command::Withdrawal {
            client: 1,
            tx: 2,
            amount: amount.clone(),
        };
        let dispute = Command::Dispute { client: 1, tx: 2 };

        ledger.apply(deposit).expect("deposit should succeed");
        ledger.apply(withdrawal).expect("withdrawal should succeed");
        ledger.apply(dispute).expect("dispute should be ignored");

        let snapshot = ledger
            .snapshots()
            .expect("snapshots should be computed")
            .pop()
            .expect("client snapshot should exist");

        assert_eq!(snapshot.available, Amount(Some(0)));
        assert_eq!(snapshot.held, Amount(Some(0)));
        assert_eq!(snapshot.total, Amount(Some(0)));
    }
}
