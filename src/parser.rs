//! Parses delimited values in pieces. The first record has the names of the fields.

use std::borrow::Cow;

use csv_core::{ReadRecordResult, Reader, ReaderBuilder};
use dbdcx::Error;

use crate::value::{BatchBuilder, Cell, Column};

pub struct Parser {
    reader: Reader,
    columns: &'static [Column],
    /// The field of each column; None before the first record
    fields: Option<Vec<Option<usize>>>,
    /// The values of the current record, the bytes written, the ends of its fields and how many there are
    output: Vec<u8>,
    written: usize,
    ends: Vec<usize>,
    ended: usize,
    pub rows: u64,
}

impl Parser {
    pub fn new(delimiter: u8, columns: &'static [Column]) -> Self {
        Self {
            reader: ReaderBuilder::new().delimiter(delimiter).build(),
            columns,
            fields: None,
            output: vec![0; 4096],
            written: 0,
            ends: vec![0; 64],
            ended: 0,
            rows: 0,
        }
    }

    /// Adds the records that end in the next piece of the file.
    pub fn push(&mut self, piece: &[u8], batch: &mut BatchBuilder) -> Result<(), Error> {
        if piece.is_empty() {
            return Ok(());
        }
        self.parse(piece, batch)
    }

    /// Adds the last record if no line break ends it.
    pub fn finish(&mut self, batch: &mut BatchBuilder) -> Result<(), Error> {
        self.parse(&[], batch)
    }

    /// An empty input is the end of the file.
    fn parse(&mut self, mut input: &[u8], batch: &mut BatchBuilder) -> Result<(), Error> {
        let end = input.is_empty();
        loop {
            let (output, ends) = (&mut self.output[self.written..], &mut self.ends[self.ended..]);
            let (result, read, written, ended) = self.reader.read_record(input, output, ends);
            input = &input[read..];
            self.written += written;
            self.ended += ended;
            match result {
                ReadRecordResult::InputEmpty if !end => return Ok(()),
                ReadRecordResult::InputEmpty => {}
                ReadRecordResult::OutputFull => self.output.resize(self.output.len() * 2, 0),
                ReadRecordResult::OutputEndsFull => self.ends.resize(self.ends.len() * 2, 0),
                ReadRecordResult::Record => {
                    self.record(batch)?;
                    (self.written, self.ended) = (0, 0);
                    // Else the next read would take the end of the input for the end of the file
                    if input.is_empty() && !end {
                        return Ok(());
                    }
                }
                ReadRecordResult::End => return Ok(()),
            }
        }
    }

    fn record(&mut self, batch: &mut BatchBuilder) -> Result<(), Error> {
        let field = |index: usize| {
            let start = if index == 0 { 0 } else { self.ends[index - 1] };
            String::from_utf8_lossy(&self.output[start..self.ends[index]])
        };
        let Some(fields) = &self.fields else {
            let names: Vec<_> = (0..self.ended).map(field).collect();
            self.fields = Some(find(self.columns, &names)?);
            return Ok(());
        };
        let cells = fields.iter().zip(self.columns).map(|(index, column)| {
            let value = index.filter(|index| *index < self.ended).map(field)?;
            cell(value, column)
        });
        batch.add(cells);
        self.rows += 1;
        Ok(())
    }
}

/// The field of each column. A file without one of them has changed, and NULL would hide that.
fn find(columns: &[Column], names: &[Cow<str>]) -> Result<Vec<Option<usize>>, Error> {
    let names: Vec<_> = names.iter().map(|name| name.trim_start_matches('\u{feff}')).collect();
    let field = |(_, known, _): &Column| {
        let field = names.iter().position(|name| name == known);
        let error = || Error::new(format!("the file has no field {known}, only {}", names.join(", ")));
        field.map(Some).ok_or_else(error)
    };
    columns.iter().map(field).collect()
}

fn cell<'a>(value: Cow<'a, str>, _: &Column) -> Cell<'a> {
    (!matches!(value.as_ref(), "" | "NA")).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Type;

    const COLUMNS: &[Column] = &[("b", "B", Type::Varchar), ("a", "A", Type::Varchar)];

    /// Parses a text in pieces of a size and returns how many rows it has.
    fn rows(text: &str, size: usize) -> Result<u64, Error> {
        let mut batch = BatchBuilder::new(COLUMNS);
        let mut parser = Parser::new(b';', COLUMNS);
        for piece in text.as_bytes().chunks(size) {
            parser.push(piece, &mut batch)?;
        }
        parser.finish(&mut batch)?;
        Ok(parser.rows)
    }

    #[test]
    fn records_can_end_anywhere() {
        let long = "x".repeat(10_000);
        for text in [
            "\u{feff}A;B\r\n1;2\r\n\r\n3;\"4\n;\"\r\n".to_owned(),
            "A;B\n1;2\n3;4".to_owned(),
            format!("A;B\n1;{long}\n3;{long}\n"),
        ] {
            for size in [1, 2, 3, 7, 100_000] {
                assert_eq!(rows(&text, size).unwrap(), 2, "{size}");
            }
        }
        assert_eq!(rows("A;B\n", 1).unwrap(), 0);
    }

    #[test]
    fn a_file_with_other_fields_is_an_error() {
        assert!(rows("<html>\n", 100).unwrap_err().0.contains("<html>"));
    }

    #[test]
    fn na_is_null() {
        let value = |text: &'static str| cell(text.into(), &COLUMNS[0]);
        assert_eq!((value("NA"), value("")), (None, None));
        assert_eq!(value("NAB").as_deref(), Some("NAB"));
    }
}
