//! Generate completions.

use ::std::{
    fs::File,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use ::clap::{CommandFactory, Parser};
use ::clap_complete::Shell;
use ::color_eyre::{Section, eyre::eyre};

/// Get default value for shell.
fn default_shell() -> Shell {
    Shell::from_env().unwrap_or(Shell::Bash)
}

/// Generate completions for cbz-recompress.
#[derive(Debug, Parser)]
struct Cli {
    /// Shell to generate completions for.
    #[arg(long, default_value_t = default_shell())]
    shell: Shell,
    /// Name of the application.
    #[arg(long, default_value = "cbz-recompress")]
    name: String,
    /// File to write completions to. if '-' write to stdout.
    #[arg(long, default_value = "-")]
    output: PathBuf,
}

fn main() -> ::color_eyre::Result<()> {
    let Cli {
        shell,
        output,
        name,
    } = Cli::parse();
    ::color_eyre::install()?;

    if output == Path::new("-") {
        ::clap_complete::generate(
            shell,
            &mut ::cbz_recompress::Cli::command(),
            name,
            &mut ::std::io::stdout().lock(),
        );
    } else {
        let mut file = File::create(&output)
            .map_err(|err| eyre!("could not create completions file at {output:?}").error(err))
            .map(BufWriter::new)?;
        ::clap_complete::generate(
            shell,
            &mut ::cbz_recompress::Cli::command(),
            name,
            &mut file,
        );
        file.flush()
            .map_err(|err| eyre!("could not flush file {output:?}").error(err))?;
    };

    Ok(())
}
