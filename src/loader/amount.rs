#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(pub Option<i64>);

impl Amount {
    pub fn checked_add(&self, other: &Self) -> Option<Self> {
        self.0
            .zip(other.0)
            .and_then(|(a, b)| a.checked_add(b))
            .map(Some)
            .map(Amount)
    }

    pub fn checked_sub(&self, other: &Self) -> Option<Self> {
        self.0
            .zip(other.0)
            .and_then(|(a, b)| a.checked_sub(b))
            .map(Some)
            .map(Amount)
    }
}

impl Default for Amount {
    fn default() -> Self {
        Self(Some(0))
    }
}

/// Partial AI generated code
impl<'de> serde::Deserialize<'de> for Amount {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = Option::<String>::deserialize(deserializer)?;

        let Some(raw) = raw else {
            return Ok(Self(None));
        };

        let raw = raw.trim();
        if raw.is_empty() {
            return Ok(Self(None));
        }

        let (whole, fractional) = match raw.split_once('.') {
            Some((whole, fractional)) => (whole, fractional),
            None => (raw, ""),
        };

        if whole.is_empty()
            || !whole.chars().all(|ch| ch.is_ascii_digit())
            || !fractional.chars().all(|ch| ch.is_ascii_digit())
        {
            return Err(serde::de::Error::custom("amount must be a decimal number"));
        }

        if fractional.len() > 4 {
            return Err(serde::de::Error::custom(
                "amount has more than 4 decimal places",
            ));
        }

        let whole = whole
            .parse::<i64>()
            .map_err(|_| serde::de::Error::custom("amount is too large"))?;
        let scaled_whole = whole
            .checked_mul(10_000)
            .ok_or_else(|| serde::de::Error::custom("amount is too large"))?;

        let mut padded = fractional.to_owned();
        while padded.len() < 4 {
            padded.push('0');
        }

        let fractional = if padded.is_empty() {
            0
        } else {
            padded
                .parse::<i64>()
                .map_err(|_| serde::de::Error::custom("amount is too large"))?
        };

        let amount = scaled_whole
            .checked_add(fractional)
            .ok_or_else(|| serde::de::Error::custom("amount is too large"))?;

        Ok(Self(Some(amount)))
    }
}

impl std::fmt::Display for Amount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = self.0.unwrap_or(0);
        let sign = if value < 0 { "-" } else { "" };
        let abs = value.abs();
        let whole = abs / 10_000;
        let fractional = abs % 10_000;

        if fractional == 0 {
            return write!(f, "{sign}{whole}");
        }

        let mut fractional = format!("{fractional:04}");
        while fractional.ends_with('0') {
            fractional.pop();
        }

        write!(f, "{sign}{whole}.{fractional}")
    }
}

/// Partial AI generated code
impl serde::Serialize for Amount {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, serde::Deserialize, PartialEq, Eq)]
    struct AmountRecord {
        amount: Amount,
    }

    /// Partial AI generated code
    fn deserialize_amount(input: &str) -> Result<Amount, csv::Error> {
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(input.as_bytes());
        let record = reader
            .deserialize::<AmountRecord>()
            .next()
            .expect("amount row should exist")?;
        Ok(record.amount)
    }

    #[test]
    fn deserializes_decimal_amount() {
        let amount = deserialize_amount("amount\n12.34\n").expect("amount should parse");

        assert_eq!(amount, Amount(Some(123400)));
    }

    #[test]
    fn accepts_whitespace_around_amount() {
        let amount = deserialize_amount("amount\n 12.34 \n").expect("amount should parse");

        assert_eq!(amount, Amount(Some(123400)));
    }

    #[test]
    fn rejects_invalid_amounts() {
        let error =
            deserialize_amount("amount\n1.23456\n").expect_err("invalid amount should be rejected");

        assert!(error.to_string().contains("more than 4 decimal places"));
    }

    #[test]
    fn formats_without_unnecessary_trailing_zeroes() {
        assert_eq!(Amount(Some(20_000)).to_string(), "2");
        assert_eq!(Amount(Some(22_000)).to_string(), "2.2");
        assert_eq!(Amount(Some(22_300)).to_string(), "2.23");
        assert_eq!(Amount(Some(22_340)).to_string(), "2.234");
    }
}
