//! Checks a library folder from the command line. The community library uses it to check each proposal, so it reads what
//! strangers write: it never follows a link, never runs anything and never uses the network.
//!
//! It ends with 0 if there is nothing to fix, 1 if there is, and 2 if it could not check.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

mod check;
mod folder;
mod output;
mod sentences;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use library_core::checks::{self, SupportFiles};
use library_core::place::{Place, understand};
use library_core::search::{Doc, Index};
use library_core::{ItemKind, ItemPath, ItemText, Lang, file, fingerprint, text};

use check::{Level, Options};
use folder::Refusal;

/// A list of files bigger than this is not the one of a proposal.
const MAX_LIST: u64 = 16 * 1024 * 1024;

#[derive(Parser)]
#[command(
    version,
    about = "Checks a library of prompts, skills, agents, processes and guides."
)]
struct Cli {
    #[command(subcommand)]
    order: Order,
}

#[derive(Subcommand)]
enum Order {
    /// Says what is wrong in a library. Ends with 0 (nothing to fix), 1 (something to fix) or 2 (it could not check).
    #[command(visible_alias = "validate")]
    Check {
        /// The folder with library.yaml.
        folder: PathBuf,
        /// Asks for everything that the community library asks for. Without it, only for what would not work.
        #[arg(long)]
        community: bool,
        /// Looks only at the files of this list: one per line, or separated by the zero byte, as `git diff --name-only
        /// -z` writes them. `-` reads the list from the standard input.
        #[arg(long, value_name = "LIST")]
        changed: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// Adds to this file a page in Markdown with the result, for people. In GitHub Actions: "$GITHUB_STEP_SUMMARY".
        #[arg(long, value_name = "FILE")]
        summary: Option<PathBuf>,
    },
    /// Finds items by what they are for.
    Search {
        folder: PathBuf,
        #[arg(required = true)]
        words: Vec<String>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
    /// The identifiers of a text: its fingerprint, the values of its `tested_hash` and `reviewed_hash`, and the one of
    /// `translated_from.hash` in its translations.
    Fingerprint {
        /// The file of an item, such as prompts/meeting-minutes.en.md.
        file: PathBuf,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    /// For a person.
    Text,
    /// For another program.
    Json,
    /// Notes beside each line in GitHub Actions.
    Github,
}

fn main() -> ExitCode {
    let done = match Cli::parse().order {
        Order::Check {
            folder,
            community,
            changed,
            format,
            summary,
        } => run_check(
            &folder,
            community,
            changed.as_deref(),
            format,
            summary.as_deref(),
        ),
        Order::Search {
            folder,
            words,
            limit,
        } => run_search(&folder, &words.join(" "), limit),
        Order::Fingerprint { file } => run_fingerprint(&file),
    };
    match done {
        Ok(code) => code,
        Err(why) => {
            // The name of a folder can carry anything.
            eprintln!("library-cli: {}", output::visible(&why));
            ExitCode::from(2)
        }
    }
}

fn refusal(why: Refusal) -> String {
    match why {
        Refusal::Folder(e) => format!("the folder cannot be opened: {e}"),
        Refusal::TooManyFiles => "there are too many files in the folder".into(),
        Refusal::TooMuchText => "the files of the folder are too big together".into(),
    }
}

/// Whoever reads the output may have stopped reading (`| head`): that is not a failure.
fn show(text: &str) -> Result<(), String> {
    match io::stdout().lock().write_all(text.as_bytes()) {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
            Err(format!("the result cannot be written: {e}"))
        }
        _ => Ok(()),
    }
}

fn run_check(
    folder: &Path,
    community: bool,
    changed: Option<&Path>,
    format: Format,
    summary: Option<&Path>,
) -> Result<ExitCode, String> {
    let changed = changed.map(read_list).transpose()?;
    let report = check::check(folder, &Options { community, changed }).map_err(refusal)?;
    show(&match format {
        Format::Text => output::text(&report, community),
        Format::Json => output::json(&report, community).map_err(|e| e.to_string())?,
        Format::Github => output::github(&report, community, &from_here(folder)),
    })?;
    if let Some(to) = summary {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(to)
            .and_then(|mut f| f.write_all(output::summary(&report, community).as_bytes()))
            .map_err(|e| format!("the summary cannot be written: {e}"))?;
    }
    Ok(ExitCode::from(u8::from(report.count(Level::Error) > 0)))
}

fn read_list(from: &Path) -> Result<BTreeSet<String>, String> {
    let source: Box<dyn Read> = if from == Path::new("-") {
        Box::new(io::stdin())
    } else {
        Box::new(
            fs::File::open(from).map_err(|e| format!("the list of files cannot be opened: {e}"))?,
        )
    };
    let mut bytes = Vec::new();
    source
        .take(MAX_LIST + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("the list of files cannot be read: {e}"))?;
    if bytes.len() as u64 > MAX_LIST {
        return Err("the list of files is too long".into());
    }
    let end = if bytes.contains(&0) { 0 } else { b'\n' };
    Ok(bytes
        .split(|b| *b == end)
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .map(|name| {
            if end == b'\n' {
                name.trim_end_matches('\r').to_owned()
            } else {
                name
            }
        })
        .map(|name| name.strip_prefix("./").map(str::to_owned).unwrap_or(name))
        .filter(|name| !name.is_empty())
        .collect())
}

/// What goes before each file so that GitHub finds it: it counts from the folder where the program was started.
fn from_here(folder: &Path) -> String {
    let mut out = String::new();
    for part in folder.components() {
        match part {
            Component::Normal(name) => {
                out.push_str(&name.to_string_lossy());
                out.push('/');
            }
            Component::CurDir => {}
            _ => return String::new(),
        }
    }
    out
}

fn run_search(folder: &Path, words: &str, limit: usize) -> Result<ExitCode, String> {
    let contents = folder::look(folder, false).map_err(refusal)?;
    let texts: Vec<(ItemPath, ItemText)> = contents
        .files
        .iter()
        .filter_map(|f| match &f.place {
            Place::Text { path, lang } => {
                Some((path.clone(), file::read(&f.read().ok()?, *lang).ok()?))
            }
            _ => None,
        })
        .collect();
    let index = Index::build(texts.iter().enumerate().map(|(n, (_, t))| {
        let doc = Doc {
            title: &t.meta.title,
            description: &t.meta.description,
            searches: &t.meta.searches,
            tags: &t.meta.tags,
            body: &t.body,
        };
        (n, t.lang, doc)
    }));
    let mut seen = BTreeSet::new();
    let mut out = String::new();
    // An item can be found in several languages: only the best one is shown.
    let found = index
        .search(words)
        .into_iter()
        .filter_map(|hit| texts.get(hit.id));
    for (path, item) in found
        .filter(|(path, _)| seen.insert(path.clone()))
        .take(limit)
    {
        out.push_str(&format!(
            "{path} ({})  {}\n",
            item.lang,
            output::visible(&item.meta.title)
        ));
    }
    let any = !out.is_empty();
    show(if any { &out } else { "Nothing was found.\n" })?;
    Ok(ExitCode::from(u8::from(!any)))
}

fn run_fingerprint(path: &Path) -> Result<ExitCode, String> {
    let name = path
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or("it is not the file of an item")?;
    let read = |path: &Path, lang| {
        let is_file = fs::symlink_metadata(path).is_ok_and(|m| m.is_file());
        let text = if is_file {
            folder::read_text(path)
        } else {
            Err("not_a_file")
        };
        let text = text.map_err(|code| sentences::sentence(code, &[]))?;
        file::read(&text, lang).map_err(|e| e.to_string())
    };
    let item = read(path, language_of(name))?;
    let mut texts = vec![item.clone()];
    // A review is of every language of the item.
    let folder = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let others: Vec<PathBuf> = fs::read_dir(folder)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| {
            e.file_name().to_str().is_some_and(|other| {
                other != name && stem(other).is_some() && stem(other) == stem(name)
            })
        })
        .map(|e| e.path())
        .collect();
    for other in others {
        let lang = other
            .file_name()
            .and_then(OsStr::to_str)
            .and_then(language_of);
        texts.push(read(&other, lang)?);
    }
    texts.sort_by_key(|t| t.lang);
    let files = match stem(name) {
        Some("SKILL") => support_files(folder)?,
        _ => SupportFiles::new(),
    };
    show(&format!(
        "fingerprint           {}\n\
         tested_hash           {}\n\
         reviewed_hash         {}\n\
         translated_from.hash  {}\n",
        fingerprint::of(&item),
        fingerprint::of_text(text::split_help(&item.body).0),
        checks::review_hash(&texts, &files),
        fingerprint::of_text(&item.body),
    ))?;
    Ok(ExitCode::SUCCESS)
}

/// The files that go with the skill of a folder.
fn support_files(folder: &Path) -> Result<SupportFiles, String> {
    let is_one = |name: &str| {
        let place = understand(&format!("{}/a/{name}", ItemKind::Skill.folder()));
        matches!(place, Some(Place::Support { .. }))
    };
    let mut files = SupportFiles::new();
    let mut pending = vec![(String::new(), folder.to_path_buf())];
    while let Some((above, folder)) = pending.pop() {
        for entry in fs::read_dir(folder).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            let Some(name) = entry.file_name().to_str().map(|n| format!("{above}{n}")) else {
                continue;
            };
            if kind.is_dir() && is_one(&format!("{name}/a.md")) {
                pending.push((format!("{name}/"), entry.path()));
            } else if kind.is_file() && is_one(&name) {
                let text = folder::read_text(&entry.path()).map_err(|code| {
                    format!(
                        "{}: {}",
                        output::visible(&name),
                        sentences::sentence(code, &[])
                    )
                })?;
                files.insert(name, text);
            }
        }
    }
    Ok(files)
}

/// The slug of `meeting-minutes.en.md`, or `SKILL` in a skill.
fn stem(name: &str) -> Option<&str> {
    let rest = name.strip_suffix(".md")?;
    Some(rest.split_once('.').map_or(rest, |(slug, _)| slug))
}

fn language_of(name: &str) -> Option<Lang> {
    let folder = ItemKind::Prompt.folder();
    match (
        name.strip_prefix("SKILL"),
        understand(&format!("{folder}/{name}")),
    ) {
        (Some(_), _) => name
            .strip_prefix("SKILL.")?
            .strip_suffix(".md")?
            .parse()
            .ok(),
        (None, Some(Place::Text { lang, .. })) => lang,
        _ => None,
    }
}
