//! The command line: `build`, `check` and `serve`.

use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use ports::driving::AppError;

/// Builds Bruno's site from site.toml and content/.
#[derive(Parser)]
#[command(name = "site")]
struct Args {
    /// The folder with site.toml and content/
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write the site to dist/
    Build,
    /// Look for problems in the content, drafts included
    Check,
    /// Preview the site on this computer; edits show on reload
    Serve {
        #[arg(long, default_value_t = 4000)]
        port: u16,
    },
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let app = bootstrap::start(&args.root);
    match args.command {
        Command::Build => {
            let built = app.build.build()?;
            println!(
                "Wrote {} files to {}:",
                built.files.len(),
                app.dist.display()
            );
            for file in built.files {
                println!("  {file}");
            }
        }
        Command::Check => {
            let found = app.check.check()?;
            println!(
                "No problems. Projects: {}, posts: {}.",
                found.projects, found.posts
            );
        }
        Command::Serve { port } => {
            // Content that needs fixing is shown in the browser, where the fix
            // shows too. Anything else stops here.
            if let Err(error) = app.build.build() {
                match error {
                    AppError::Invalid(_) => eprintln!("{error}"),
                    other => return Err(other.into()),
                }
            }
            web::serve(app.build, app.dist, port, |address| {
                println!("Preview: http://{address} (Ctrl-C stops it)");
            })
            .map_err(|e| format!("cannot serve on port {port}: {e}"))?;
        }
    }
    Ok(())
}
