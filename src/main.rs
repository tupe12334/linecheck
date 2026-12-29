mod args;
mod display;
mod fatal;
mod options;

use anyhow::Result;
use args::Args;
use clap::Parser;
use display::{print_json, print_status, print_violations};
use fatal::fail;
use linecheck::{config::ConfigResolver, error::CwdError, files::scan_files};
use options::check_options;

fn main() -> Result<()> {
    let args = Args::parse();
    let mut resolver = ConfigResolver::new(args.config_path(), "linecheck.yml");
    let opts = check_options(&args);
    let cwd = std::env::current_dir().unwrap_or_else(|e| fail(&CwdError(e)));
    // A bad root config is reported only after the missing paths are.
    let (exclude, root_error) = match resolver.try_resolve(&cwd.join("__")) {
        Ok(cfg) => (cfg.map(|c| c.exclude).unwrap_or_default(), None),
        Err(e) => (Vec::new(), Some(e)),
    };
    let (files, missing, unreadable) = scan_files(&args.paths, &exclude);
    for e in &missing {
        eprintln!("{e}");
    }
    for e in &unreadable {
        eprintln!("{e}");
    }
    let config_error =
        root_error.or_else(|| files.iter().find_map(|f| resolver.try_resolve(f).err()));
    if let Some(e) = config_error {
        fail(&e);
    }
    let mut has_error = !missing.is_empty() || !unreadable.is_empty();
    if args.json {
        print_json(&files, &mut resolver, &opts, args.status, &mut has_error);
    } else if args.status {
        print_status(&files, &mut resolver, &opts, &mut has_error);
    } else {
        print_violations(&files, &mut resolver, &opts, &mut has_error);
    }
    if has_error {
        std::process::exit(1);
    }
    Ok(())
}
