#[derive(Debug)]
pub enum CsvInputError {
    Csv(csv::Error),
    UnknownTransactionType(String),
}

impl From<csv::Error> for CsvInputError {
    fn from(value: csv::Error) -> Self {
        Self::Csv(value)
    }
}

#[derive(Debug)]
pub enum CsvOutputError {
    Csv(csv::Error),
    Io(std::io::Error),
}

impl From<csv::Error> for CsvOutputError {
    fn from(value: csv::Error) -> Self {
        Self::Csv(value)
    }
}

impl From<std::io::Error> for CsvOutputError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

pub struct CsvTransactionSource<R: std::io::Read> {
    records: csv::DeserializeRecordsIntoIter<R, super::transaction::Transaction>,
}

impl<R: std::io::Read> CsvTransactionSource<R> {
    pub fn new(reader: R) -> Self {
        let csv_reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(reader);

        Self {
            records: csv_reader.into_deserialize(),
        }
    }
}

impl<R: std::io::Read> Iterator for CsvTransactionSource<R> {
    type Item = Result<super::transaction::Transaction, CsvInputError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.records
            .next()
            .map(|record| record.map_err(CsvInputError::from))
    }
}

pub struct CsvWriter<W: std::io::Write> {
    writer: csv::Writer<W>,
}

// Partial AI generated code
impl<W: std::io::Write> CsvWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer: csv::WriterBuilder::new().from_writer(writer),
        }
    }

    pub fn write_data<I, T>(&mut self, data: I) -> Result<(), CsvOutputError>
    where
        I: IntoIterator<Item = T>,
        T: serde::Serialize,
    {
        for row in data {
            // In order to have a white space after the delimiter (comma)
            // we would need a custom serializer, a for in with writeln! and whitespace padding
            self.writer.serialize(row)?;
        }

        self.writer.flush()?;
        Ok(())
    }
}
