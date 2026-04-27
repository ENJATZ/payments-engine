# Payments Engine

Simple payments engine which reads a series of transactions from CSV, implements a ledger which accounts for clients balance, handles disputes and chargebacks. It outputs the state of the clients' accounts to a CSV.

### Application Layers

```mermaid
flowchart TD
    A[application layer]
    B[domain layer]
    C[loader layer]
    
    A --> B
    B --> C
```

### Transcation type

```rust
#[derive(Debug, serde::Deserialize)]
pub struct Transaction {
    pub r#type: TransactionType,
    #[serde(rename = "client")]
    pub client_id: ClientId,
    #[serde(rename = "tx")]
    pub tx_id: TxId,
    pub amount: super::amount::Amount,
}
```

A `Transcation` is a line in csv (current database), each line having `type`, `client_id`, `tx_id` and `amount`. Transaction type can either be: `deposit`, `withdrawal`, `dispute`, `resolve`, or `chargeback`.

Correctness is covered with unit tests around amount parsing / formatting and ledger behaviour, plus e2e tests in the application layer.

### Notes

For safety and robustness, invalid CSV rows fail with an input error, arithmetic overflow returns a ledger error, and invalid dispute flows are ignored instead of crashing the application.

For efficiency, transactions are streamed through the application one by one instead of loading the whole input into memory first.

Maintainability was preferred, therefore the code is split into small layers with CSV loading, domain logic, and application flow separated.

Partial / Assist AI has been used in the code for auto-complete/in-line suggestions.