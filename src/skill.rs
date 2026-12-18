use crate::error::{Result, TyposError};
use crate::output;
use std::path::PathBuf;

const SKILL_MD: &str = r#"---
name: typos
description: Convert Markdown or Typst files into branded PDFs using the `typos` CLI and `typos.toml` profiles. Use whenever generating PDFs with `typos`, writing Markdown/Typst intended for `typos`, or configuring `typos.toml`.
---

# typos — Agent Usage Guide

`typos` converts Markdown (`.md`) or Typst (`.typ`) documents into branded PDFs using an embedded Typst compiler and profiles from the nearest `typos.toml`.

## Commands

| Task | Command |
| --- | --- |
| List profiles in nearest `typos.toml` | `typos list` |
| Convert one file | `typos convert doc.md --profile <name> [-o out.pdf] [--open]` |
| Convert directory recursively (mirrors subdirs into `-o`) | `typos batch ./docs --profile <name> [-o ./docs/pdf]` |
| Watch file or directory | `typos watch ./docs --profile <name> [-o ./docs/pdf]` |
| Create starter `typos.toml` | `typos init` |

Multiple profiles: `--profile a,b` or `--profile all` (appends `_<profile>.pdf`).

## Markdown Authoring Rules for `typos`

- **Math uses Typst syntax, NOT LaTeX.**
  - Inline: `$alpha + beta$`, `$Sigma^*$` (no spaces right next to `$`; `$ x $` is literal text).
  - Display: `$$delta(q_0, w) = q_1$$`
  - Never use LaTeX macros (`\left`, `\right`, `\frac`, `\begin{aligned}`) — Typst will fail with `unknown variable`.
  - Clean Unicode math (`Σ*`, `ε`, `δ`, `⊢*`, `→`, `∈`, `∀`, `∃`, `∅`) works everywhere in prose and code blocks.
- **Supported Markdown:** CommonMark + GFM tables, strikethrough, task lists, autolinks, fenced code blocks, relative images (resolved from the `.md` file's directory, then `typos.toml` directory), and inline `<sub>`/`<sup>`/`<br>`. Other raw HTML is ignored.
- **TOML Front Matter (`+++` or `---` on line 1):** Override any `typos.toml` profile field per document:
  ```markdown
  +++
  [identity]
  author = "Co-Author"
  [layout]
  header_text = "Draft"
  +++
  ```
"#;

pub(crate) fn run(install: bool) -> Result<()> {
    if !install {
        print!("{SKILL_MD}");
        return Ok(());
    }

    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or_else(|| {
            TyposError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "could not determine home directory ($HOME / %USERPROFILE%)",
            ))
        })?;

    let dest = home
        .join(".agents")
        .join("skills")
        .join("typos")
        .join("SKILL.md");
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&dest, SKILL_MD)?;
    output::ok("skill", &format!("installed → {}", dest.display()));
    Ok(())
}
