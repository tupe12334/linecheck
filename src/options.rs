use crate::args::Args;
use linecheck::{checker::CheckOptions, preset::Preset};

/// Builds the check options from the preset flags and `--max-lines`.
pub fn check_options(args: &Args) -> CheckOptions {
    let preset = args
        .strict
        .then_some(Preset::Strict)
        .or(args.default_preset.then_some(Preset::Default))
        .or(args.loose.then_some(Preset::Loose))
        .or(args.free.then_some(Preset::Free));
    let (fallback_warn, fallback_error) = preset.map(|p: Preset| p.limits()).unwrap_or((
        Some(linecheck::preset::DEFAULT_WARN),
        Some(linecheck::preset::DEFAULT_ERROR),
    ));
    CheckOptions {
        max_lines: args.max_lines,
        fallback_warn,
        fallback_error,
    }
}
