use crate::config::ResolvedProfile;
use crate::error::{Result, TyposError};
use crate::{frontmatter, markdown, output, render};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub(crate) type BatchResults = Vec<(PathBuf, Vec<(String, Result<PathBuf>)>)>;

/// Where converted PDFs should be written.
#[derive(Copy, Clone, Debug)]
pub(crate) enum OutputTarget<'a> {
    /// Use the profile's `output_dir`, or write alongside each source file.
    Default,
    /// Exact PDF file path (valid only for a single source file and single profile).
    File(&'a Path),
    /// Output directory mirroring relative subdirectories under `source_root`.
    Dir {
        out_dir: &'a Path,
        source_root: &'a Path,
    },
}

/// Convert a single source file (.md or .typ) with one profile.
/// Returns the path of the written PDF.
pub(crate) fn convert_file(
    src_path: &Path,
    profile: &ResolvedProfile,
    target: OutputTarget<'_>,
    suffix_profile_name: bool,
) -> Result<PathBuf> {
    let source = std::fs::read_to_string(src_path)?;
    let (fm_overrides, body) = frontmatter::split(&source);
    let effective_profile = profile.clone().with_overrides(&fm_overrides);

    let typst_content = match source_kind(src_path) {
        SourceKind::Typst => body.to_string(),
        SourceKind::Markdown => markdown::to_typst(body),
    };

    let pdf_bytes = render::render(&typst_content, &effective_profile, src_path.parent())?;

    let pdf_path = output_path(src_path, &effective_profile, target, suffix_profile_name)?;
    if let Some(parent) = pdf_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&pdf_path, pdf_bytes)?;
    Ok(pdf_path)
}

/// Convert a single file with multiple profiles.
pub(crate) fn convert_file_multi(
    src_path: &Path,
    profiles: &[ResolvedProfile],
    target: OutputTarget<'_>,
) -> Vec<(String, Result<PathBuf>)> {
    let suffix = profiles.len() > 1;
    profiles
        .iter()
        .map(|profile| {
            let result = convert_file(src_path, profile, target, suffix);
            (profile.name.clone(), result)
        })
        .collect()
}

/// Convert all .md/.typ files under `dir` with multiple profiles, in parallel.
pub(crate) fn batch(
    dir: &Path,
    profiles: &[ResolvedProfile],
    output_dir: Option<&Path>,
) -> BatchResults {
    use rayon::prelude::*;

    let target = match output_dir {
        Some(out_dir) => OutputTarget::Dir {
            out_dir,
            source_root: dir,
        },
        None => OutputTarget::Default,
    };

    let files: Vec<PathBuf> = WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| match e {
            Ok(entry) => Some(entry),
            Err(err) => {
                output::warn(&format!("walkdir: {}", err));
                None
            }
        })
        .filter(|e| e.file_type().is_file() && is_supported_source(e.path()))
        .map(|e| e.path().to_owned())
        .collect();

    files
        .into_par_iter()
        .map(|path| {
            let results = convert_file_multi(&path, profiles, target);
            (path, results)
        })
        .collect()
}

/// Print a conversion result to the terminal.
pub(crate) fn print_result(src_path: &Path, profile_name: &str, result: &Result<PathBuf>) {
    let name = output::short_path(src_path);
    match result {
        Ok(pdf_path) => output::ok(&name, &format!("→ {}", output::short_path(pdf_path))),
        Err(e) => output::fail(&name, profile_name, &e.to_string()),
    }
}

#[derive(Copy, Clone)]
enum SourceKind {
    Markdown,
    Typst,
}

fn source_kind(path: &Path) -> SourceKind {
    match path.extension().and_then(|e| e.to_str()) {
        Some("typ") => SourceKind::Typst,
        _ => SourceKind::Markdown,
    }
}

pub(crate) fn is_supported_source(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("md" | "typ")
    )
}

fn output_path(
    src_path: &Path,
    profile: &ResolvedProfile,
    target: OutputTarget<'_>,
    suffix_profile_name: bool,
) -> Result<PathBuf> {
    if let OutputTarget::File(out) = target {
        return Ok(out.to_path_buf());
    }

    let stem = src_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| {
            TyposError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "input file has no valid UTF-8 stem",
            ))
        })?;

    let filename = if suffix_profile_name {
        format!("{}_{}.pdf", stem, profile.name)
    } else {
        format!("{}.pdf", stem)
    };

    match target {
        OutputTarget::File(_) => unreachable!("handled above"),
        OutputTarget::Dir {
            out_dir,
            source_root,
        } => {
            let rel_parent = src_path
                .parent()
                .and_then(|p| p.strip_prefix(source_root).ok())
                .unwrap_or_else(|| Path::new(""));
            Ok(out_dir.join(rel_parent).join(&filename))
        }
        OutputTarget::Default => {
            let dir = profile
                .layout
                .output_dir
                .as_deref()
                .unwrap_or_else(|| src_path.parent().unwrap_or(Path::new(".")));
            Ok(dir.join(&filename))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TyposConfig;

    fn test_profile(name: &str) -> ResolvedProfile {
        let cfg: TyposConfig = toml::from_str(&format!("[[profiles]]\nname = \"{name}\"\n"))
            .expect("valid minimal profile");
        cfg.resolve(Path::new(".")).into_iter().next().unwrap()
    }

    #[test]
    fn dir_target_mirrors_subdirectories() {
        let profile = test_profile("hs-fulda");
        let target = OutputTarget::Dir {
            out_dir: Path::new("lernen/pdf"),
            source_root: Path::new("lernen"),
        };

        let a = output_path(
            Path::new("lernen/01-basics/01-theorie.md"),
            &profile,
            target,
            false,
        )
        .unwrap();
        let b = output_path(
            Path::new("lernen/02-regex/01-theorie.md"),
            &profile,
            target,
            false,
        )
        .unwrap();
        let root_file =
            output_path(Path::new("lernen/00-plan.md"), &profile, target, false).unwrap();

        assert_eq!(a, PathBuf::from("lernen/pdf/01-basics/01-theorie.pdf"));
        assert_eq!(b, PathBuf::from("lernen/pdf/02-regex/01-theorie.pdf"));
        assert_eq!(root_file, PathBuf::from("lernen/pdf/00-plan.pdf"));
    }

    #[test]
    fn dir_target_appends_profile_suffix_for_multi_profile() {
        let profile = test_profile("luca");
        let target = OutputTarget::Dir {
            out_dir: Path::new("out"),
            source_root: Path::new("docs"),
        };
        let p = output_path(Path::new("docs/sub/report.md"), &profile, target, true).unwrap();
        assert_eq!(p, PathBuf::from("out/sub/report_luca.pdf"));
    }

    #[test]
    fn file_target_returns_exact_path() {
        let profile = test_profile("luca");
        let p = output_path(
            Path::new("docs/report.md"),
            &profile,
            OutputTarget::File(Path::new("custom/out.pdf")),
            false,
        )
        .unwrap();
        assert_eq!(p, PathBuf::from("custom/out.pdf"));
    }
}
