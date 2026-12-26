//! Table functions that read files of delimited values while they arrive.

use std::marker::PhantomData;

use dbdcx::Error;
use dbdcx::arrow_buffer::Buffer;
use dbdcx::functions::{Description, Function, HostContext, Metadata, RunContext, TableWork, Unit, Worker};
use dbdcx::runtime::logging::Level;
use serde_json::json;

use crate::http::{self, Url, log};
use crate::parser::Parser;
use crate::value::{self, BatchBuilder, Column};

/// What a function asks for, and the columns of its rows.
pub trait Source: 'static {
    const DELIMITER: u8;
    const COLUMNS: &'static [Column];

    /// The URL for the arguments of a call. Planning checks them with it.
    fn url(call: &Metadata) -> Result<Url, Error>;
}

pub struct Read<S>(PhantomData<S>);

impl<S: Source> Function for Read<S> {
    /// The columns are known, so planning needs no requests.
    async fn describe_call(call: &Metadata, _: &HostContext) -> Result<Description, Error> {
        S::url(call)?;
        Ok(Description {
            progress: Unit::Rows,
            ..Description::from_schema(&value::schema(S::COLUMNS))?
        })
    }

    async fn run(call: &Metadata, cx: &mut RunContext) -> Result<(), Error> {
        let work = TableWork::new(read::<S>).constant_state(call.bytes());
        cx.yield_work(work.produces_output()).await?;
        Ok(())
    }
}

async fn read<S: Source>(call: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let url = S::url(&Metadata::parse(call.to_vec())?)?;
    let mut response = http::send(worker.host(), &url.0).await?;
    let mut batch = BatchBuilder::new(S::COLUMNS);
    let mut parser = Parser::new(S::DELIMITER, S::COLUMNS);
    while let Some(body) = response.next().await? {
        for piece in body.chunks(PIECE) {
            parser.push(piece, &mut batch)?;
            if batch.is_full() {
                batch.emit(worker).await?;
            }
        }
    }
    parser.finish(&mut batch)?;
    batch.emit(worker).await?;
    log(Level::Trace, "read", json!({"rows": parser.rows}));
    Ok(Vec::new())
}

/// The bytes that are parsed before the rows are emitted, so that outputs stay small if a host gives large pieces.
const PIECE: usize = 64 * 1024;
