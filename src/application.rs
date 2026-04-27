use crate::{domain, loader};

#[derive(Debug)]
pub enum ApplicationError {
    Input(loader::csv::CsvInputError),
    Output(loader::csv::CsvOutputError),
    Ledger(domain::ledger::LedgerError),
}

impl From<loader::csv::CsvInputError> for ApplicationError {
    fn from(value: loader::csv::CsvInputError) -> Self {
        Self::Input(value)
    }
}

impl From<loader::csv::CsvOutputError> for ApplicationError {
    fn from(value: loader::csv::CsvOutputError) -> Self {
        Self::Output(value)
    }
}

pub fn run<R: std::io::Read, W: std::io::Write>(
    reader: R,
    writer: W,
) -> Result<(), ApplicationError> {
    let mut ledger = domain::ledger::Ledger::new();

    for transaction in loader::csv::CsvTransactionSource::new(reader) {
        ledger
            .apply(transaction?.into())
            .map_err(ApplicationError::Ledger)?;
    }

    let snapshots = ledger.snapshots().map_err(ApplicationError::Ledger)?;
    let mut csv_writer = loader::csv::CsvWriter::new(writer);
    csv_writer.write_data(snapshots)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn processes_transactions_end_to_end() {
        let input = "\
<REMOVED>
";

        let mut output = Vec::new();
        super::run(std::io::Cursor::new(input.as_bytes()), &mut output)
            .expect("application should succeed");

        let rendered = String::from_utf8(output).expect("output should be utf-8");
        assert_eq!(
            rendered,
            "\
<REMOVED>
"
        );
    }

    #[test]
    fn applies_dispute_lifecycle() {
        let input = "\
<REMOVED>
";

        let mut output = Vec::new();
        super::run(std::io::Cursor::new(input.as_bytes()), &mut output)
            .expect("application should succeed");

        let rendered = String::from_utf8(output).expect("output should be utf-8");
        assert_eq!(
            rendered,
            "\
<REMOVED>
"
        );
    }
}
