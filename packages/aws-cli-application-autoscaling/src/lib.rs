#[allow(warnings)]
#[rustfmt::skip]
mod bindings;
mod commands;
mod config;

#[cfg(test)]
mod test_utils;

mod application_autoscaling;

use bindings::exports::wasi::cli::run::Guest;

struct Component;

impl Guest for Component {
    fn run() -> std::result::Result<(), ()> {
        aws_cli_common::logger::init();
        std::panic::set_hook(Box::new(move |panic_info| {
            eprintln!("Internal unhandled panic:\n{:?}!", panic_info);
            std::process::exit(1);
        }));
        match wstd::runtime::block_on(commands::run()) {
            Ok(_) => {
                tracing::debug!("Success");
            }
            Err(err) => {
                tracing::debug!("Failure");
                eprintln!("{:?}", err);
            }
        };
        Ok(())
    }
}

bindings::export!(Component with_types_in bindings);
