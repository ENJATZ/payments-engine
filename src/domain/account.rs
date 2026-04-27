use crate::loader;
use crate::loader::amount::Amount;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Account {
    available: Amount,
    held: Amount,
    locked: bool,
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct AccountSnapshot {
    #[serde(rename = "client")]
    pub client_id: loader::transaction::ClientId,
    pub available: Amount,
    pub held: Amount,
    pub total: Amount,
    pub locked: bool,
}

impl Account {
    pub fn deposit(&mut self, amount: &Amount) -> Result<(), super::ledger::LedgerError> {
        self.available = self
            .available
            .checked_add(amount)
            .ok_or(super::ledger::LedgerError::Overflow)?;
        Ok(())
    }

    pub fn withdraw(&mut self, amount: &Amount) -> Result<bool, super::ledger::LedgerError> {
        if self.available < *amount {
            return Ok(false);
        }

        self.available = self
            .available
            .checked_sub(amount)
            .ok_or(super::ledger::LedgerError::Overflow)?;
        Ok(true)
    }

    pub fn hold(&mut self, amount: &Amount) -> Result<(), super::ledger::LedgerError> {
        self.available = self
            .available
            .checked_sub(amount)
            .ok_or(super::ledger::LedgerError::Overflow)?;
        self.held = self
            .held
            .checked_add(amount)
            .ok_or(super::ledger::LedgerError::Overflow)?;
        Ok(())
    }

    pub fn release(&mut self, amount: &Amount) -> Result<(), super::ledger::LedgerError> {
        self.held =
            self.held
                .checked_sub(amount)
                .ok_or(super::ledger::LedgerError::InvariantViolation(
                    "held funds underflow",
                ))?;
        self.available = self
            .available
            .checked_add(amount)
            .ok_or(super::ledger::LedgerError::Overflow)?;
        Ok(())
    }

    pub fn chargeback(&mut self, amount: &Amount) -> Result<(), super::ledger::LedgerError> {
        self.held =
            self.held
                .checked_sub(amount)
                .ok_or(super::ledger::LedgerError::InvariantViolation(
                    "held funds underflow",
                ))?;
        self.locked = true;
        Ok(())
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    pub fn snapshot(
        &self,
        client: loader::transaction::ClientId,
    ) -> Result<AccountSnapshot, super::ledger::LedgerError> {
        Ok(AccountSnapshot {
            client_id: client,
            available: self.available.clone(),
            held: self.held.clone(),
            total: self
                .available
                .checked_add(&self.held)
                .ok_or(super::ledger::LedgerError::Overflow)?,
            locked: self.locked,
        })
    }
}
