#![forbid(unsafe_code)]

use std::{
    io::{self, Read, Write},
    process::ExitCode,
};

use milan_agent_core::runtime::{self, Request, Status};

const INPUT_BYTES: u64 = 8 * 1024 * 1024;

fn write_json(value: &impl serde::Serialize) -> io::Result<()> {
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, value)?;
    output.write_all(b"\n")
}

fn error(code: &'static str) -> ExitCode {
    let _ = write_json(&serde_json::json!({ "version": 1, "error": code }));
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    if let Some(arg) = arguments.next() {
        if arg == "--capabilities" && arguments.next().is_none() {
            return if write_json(&runtime::CAPABILITIES).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            };
        }
        return error("agent_usage");
    }
    let mut input = Vec::new();
    if io::stdin()
        .take(INPUT_BYTES + 1)
        .read_to_end(&mut input)
        .is_err()
    {
        return error("agent_input_unreadable");
    }
    if input.len() as u64 > INPUT_BYTES {
        return error("agent_input_limit");
    }
    let Ok(request) = serde_json::from_slice::<Request>(&input) else {
        return error("agent_invalid_request");
    };
    match runtime::run(request, || false) {
        Ok(report) => {
            if write_json(&report).is_err() {
                ExitCode::FAILURE
            } else if report.status == Status::Complete {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(3)
            }
        }
        Err(code) => error(code),
    }
}
