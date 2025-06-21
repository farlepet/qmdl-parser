use std::{
    env,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write},
    process::exit,
};

use anyhow::Result;
use tracing::{debug, error, info, warn};

use crate::qmdl::{QmdlPacket, QMDL_SEPARATOR};

mod qmdl;

fn main() -> Result<()> {
    let _ = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .try_init();

    let args: Vec<_> = env::args().collect();
    if args.len() > 3 {
        error!("Usage: {} [QMDL file] [Output file]", args[0]);
        exit(-1);
    }

    let input_filename = args.get(1).cloned().unwrap_or("-".to_string());
    let output_filename = args.get(2).cloned().unwrap_or("-".to_string());

    let mut input: Box<dyn BufRead> = if input_filename == "-" {
        Box::new(BufReader::new(std::io::stdin()))
    } else {
        Box::new(BufReader::new(File::open(input_filename)?))
    };

    let mut output: Box<dyn Write> = if output_filename == "-" {
        Box::new(BufWriter::new(std::io::stdout()))
    } else {
        Box::new(BufWriter::new(
            File::options()
                .append(true)
                .create(true)
                .open(output_filename)?,
        ))
    };

    writeln!(output, "Time, File, Message")?;

    let mut msg = vec![];

    loop {
        msg.clear();
        let n_bytes = input.read_until(QMDL_SEPARATOR, &mut msg)?;

        if n_bytes == 0 {
            break;
        }

        let packet = match QmdlPacket::from_data(&msg) {
            Ok(packet) => packet,
            Err(e) => {
                warn!("Error parsing packet: {}", e);
                continue;
            }
        };

        match packet {
            QmdlPacket::Unknown(id) => {
                error!("Unknown packet ID: {}", id);
            }
            QmdlPacket::Other(id) => {
                info!("Unhandled packet type: {:?} => {:?}", id, msg);
            }
            QmdlPacket::ExtMessage(packet) => {
                debug!("Ext message: {:?}", packet);
                writeln!(
                    output,
                    "{},{}:{},\"{}\"",
                    packet.timestamp.to_rfc3339(),
                    packet.file,
                    packet.line_number,
                    csv_quote_format(&packet.message),
                )?;
            }
        }
    }

    output.flush()?;

    Ok(())
}

fn csv_quote_format(value: &str) -> String {
    /* Newlines seen in logs so far have been before or after a message, and
     * does not split portions of a message */
    value.replace('"', "\\\"").replace('\n', " ")
}
