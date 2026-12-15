<div align="center">

# typos

**A self-contained Markdown and Typst to branded PDF converter**

Build consistent PDFs from Markdown or Typst without installing Pandoc, LaTeX, or a separate Typst runtime.

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Version](https://img.shields.io/github/v/release/LuMiSxh/typos)](https://github.com/LuMiSxh/typos/releases)

[Overview](#overview) • [Features](#features) • [Installation](#installation) • [Quick Start](#quick-start) • [Development](#development)

</div>

---

## Overview

`typos` combines document content with a named profile from `typos.toml`, renders the result through an embedded Typst compiler, and writes a PDF. Profiles keep logos, fonts, colors, identity fields, and layout choices reusable across documents.

```text
Markdown or Typst + typos.toml profile → embedded Typst compiler → PDF
```

## Features

- Single cross-platform binary with the compiler and default fonts included
- Markdown and raw Typst input, including native Typst math
- Reusable profiles with inheritance and variable references
- Per-document TOML front matter
- Custom Typst templates, fonts, logos, colors, and metadata
- Batch conversion and file watching
- Interactive prompts when run without a subcommand

## Installation

Download a binary from [GitHub Releases](https://github.com/LuMiSxh/typos/releases), or use an installer:

```sh
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/LuMiSxh/typos/main/install.sh | sh
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/LuMiSxh/typos/main/install.ps1 | iex
```

To build from source:

```sh
git clone https://github.com/LuMiSxh/typos.git
cd typos
cargo install --path .
```

## Quick Start

Create a configuration, select a profile, and convert a document:

```sh
typos init
typos convert report.md --profile my_brand
```

Common workflows:

```sh
# Open the generated PDF
typos convert report.md --profile my_brand --open

# Render several profiles
typos convert report.md --profile brand_a,brand_b

# Process Typst directly
typos convert report.typ --profile my_brand

# Convert or watch a directory
typos batch ./docs --profile all
typos watch ./docs --profile my_brand
```

## Configuration

Profiles live in the nearest `typos.toml`:

```toml
[[profiles]]
name = "acme"

[profiles.identity]
display_name = "ACME Corp"
author = "Jane Smith"

[profiles.colors]
primary = "#E63946"
heading = "$colors.primary"

[profiles.layout]
logo = "assets/acme-logo.png"
```

A document can override profile fields with TOML front matter:

```markdown
+++
author = "Co-Author Name"
header_text = "Draft"
+++

# Report
```

See [CONFIGURATION.md](CONFIGURATION.md) for every field, inheritance, custom variables, fonts, front matter, and the template API.

### Math

Markdown math is passed to Typst, so expressions use Typst syntax rather than LaTeX syntax:

```markdown
Inline: $alpha + beta$

Display: $$R = mat(cos theta, -sin theta; sin theta, cos theta)$$
```

Keep content directly inside the dollar delimiters; `$ alpha $` is treated as literal text.

## Commands

| Command | Purpose |
| --- | --- |
| `typos convert <file>` | Convert one Markdown or Typst document |
| `typos batch <dir>` | Convert documents below a directory in parallel |
| `typos watch <path>` | Rebuild when a file changes |
| `typos list` | Show profiles from the active configuration |
| `typos init` | Create a starter `typos.toml` |
| `typos skill [--install]` | Print or install the agent `SKILL.md` guide |

Run `typos <command> --help` for all options.

## Development

```sh
cargo build
cargo test
cargo clippy
```

## Documentation

- [Configuration and template reference](CONFIGURATION.md)
- [Changelog](CHANGELOG.md)

## License

`typos` is licensed under the [MIT License](LICENSE).
