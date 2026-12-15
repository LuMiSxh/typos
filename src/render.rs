use std::collections::HashMap;
use std::path::Path;
use typst_layout::PagedDocument;
use crate::config::ResolvedProfile;
use crate::error::{Result, TyposError};
use crate::font::{ResolvedFont, resolve as resolve_font};
use crate::world::{TyposWorld, collect_fonts};
use crate::template;

/// Compile a Typst content string (already converted from Markdown if applicable)
/// to PDF bytes using the given profile's branding and template.
pub(crate) fn render(
    typst_content: &str,
    profile: &ResolvedProfile,
    source_dir: Option<&Path>,
) -> Result<Vec<u8>> {
    let source = template::assemble(profile, typst_content)?;

    let mut extra_font_bytes: Vec<Vec<u8>> = Vec::new();
    for font_spec in [&profile.fonts.main, &profile.fonts.mono] {
        match resolve_font(font_spec, &profile.config_dir)? {
            ResolvedFont::SystemName => {}
            ResolvedFont::Bytes(bytes) => extra_font_bytes.push(bytes),
        }
    }

    let mut files: HashMap<String, Vec<u8>> = HashMap::new();
    if let Some(logo_path) = &profile.layout.logo
        && logo_path.is_file()
    {
        let bytes = std::fs::read(logo_path)?;
        files.insert(template::logo_virtual_path(logo_path), bytes);
    }

    let mut search_dirs = Vec::with_capacity(2);
    if let Some(dir) = source_dir
        && !dir.as_os_str().is_empty()
    {
        search_dirs.push(dir.to_path_buf());
    }
    if search_dirs.first().is_none_or(|d| d != &profile.config_dir) {
        search_dirs.push(profile.config_dir.clone());
    }

    let fonts = collect_fonts(extra_font_bytes);
    let world = TyposWorld::new(source, fonts, files, search_dirs);
    compile_pdf(&world, typst_content)
}

fn compile_pdf(world: &TyposWorld, typst_content: &str) -> Result<Vec<u8>> {
    let result = typst::compile::<PagedDocument>(world);
    let document = result.output.map_err(|errors| {
        let mut msgs: Vec<_> = errors
            .iter()
            .map(|e| {
                let mut s = e.message.to_string();
                for hint in &e.hints {
                    s.push_str(&format!(" (hint: {})", hint.v));
                }
                s
            })
            .collect();
        if looks_like_latex_math(typst_content) {
            msgs.push(
                "hint: typos uses Typst math syntax, not LaTeX (run 'typos skill' for examples)"
                    .to_string(),
            );
        }
        TyposError::Compile(msgs.join("; "))
    })?;

    typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default()).map_err(|errors| {
        let msgs: Vec<_> = errors.iter().map(|e| e.message.to_string()).collect();
        TyposError::PdfExport(msgs.join("; "))
    })
}

/// Detect common LaTeX commands (`\left`, `\frac`, `\begin`, etc.) inside `$...$` math.
fn looks_like_latex_math(typst_content: &str) -> bool {
    let mut in_math = false;
    let mut chars = typst_content.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if in_math && chars.peek().is_some_and(char::is_ascii_alphabetic) {
                return true;
            }
            chars.next();
            continue;
        }
        if ch == '$' {
            in_math = !in_math;
        }
    }
    false
}
