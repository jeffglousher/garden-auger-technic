use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::process::{Command, ExitCode};

const NOTES: &str = "docs/validation.md";
const RECORD: &str = "docs/release-files.txt";
const INPUTS: [&str; 3] = ["cad/", "print/", NOTES];

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn git(args: &[&str]) -> Result<String> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        return Err(format!(
            "git {}: {}",
            args[0],
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn files(command: &[&str]) -> Result<String> {
    git(&[command, &["--"], &INPUTS].concat())
}

fn snapshot() -> Result<String> {
    if !git(&["rev-parse", "--show-prefix"])?.trim().is_empty() {
        return Err("Run this from the root of a new Git repository for your model.".into());
    }

    let unstaged = files(&["diff", "--name-only", "-z"])?;
    let untracked = files(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    if !unstaged.is_empty() || !untracked.is_empty() {
        let paths = format!("{unstaged}{untracked}").replace('\0', "\n  ");
        return Err(format!(
            "Stage the final CAD, print files and notes first:\n  {}",
            paths.trim_end()
        )
        .into());
    }

    let mut record = String::new();
    let mut has_model = false;
    let mut has_3mf = false;
    let mut has_notes = false;
    for entry in files(&["ls-files", "--stage", "-z"])?.split_terminator('\0') {
        let (metadata, path) = entry.split_once('\t').ok_or("Invalid Git index entry")?;
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".gcode") || lower.ends_with(".gcode.3mf") {
            return Err(
                format!("Remove {path} from Git and keep generated G-code in .build/.").into(),
            );
        }
        let model = lower.starts_with("cad/") && lower.ends_with(".limo");
        let project = lower.starts_with("print/") && lower.ends_with(".3mf");
        let mesh = lower.starts_with("print/parts/") && lower.ends_with(".stl");
        let notes = path == NOTES;
        if !(model || project || mesh || notes) {
            continue;
        }

        let mut fields = metadata.split(' ');
        let mode = fields.next();
        let oid = fields.next().ok_or("Missing Git blob ID")?;
        if mode != Some("100644") || fields.next() != Some("0") || path.contains(['\n', '\r', '\t'])
        {
            return Err(
                format!("Expected a staged regular file with a plain name: {path:?}").into(),
            );
        }
        if fs::metadata(path)?.len() == 0 {
            return Err(format!("File is empty: {path}").into());
        }
        record.push_str(&format!("{oid}\t{path}\n"));
        has_model |= model;
        has_3mf |= project;
        has_notes |= notes;
    }

    if !(has_model && has_3mf && has_notes) {
        return Err(
            "Stage a .limo in cad/, a reopenable .3mf in print/ and docs/validation.md.".into(),
        );
    }
    Ok(record)
}

fn differences(before: &str, now: &str) -> String {
    let previous: BTreeSet<_> = before.lines().collect();
    let current: BTreeSet<_> = now.lines().collect();
    let paths: BTreeSet<_> = previous
        .symmetric_difference(&current)
        .filter_map(|entry| entry.split_once('\t').map(|(_, path)| path))
        .collect();
    paths.into_iter().collect::<Vec<_>>().join("\n  ")
}

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let action = args.next();
    if args.next().is_some() || !matches!(action.as_deref(), Some("record" | "check")) {
        return Err("Usage: cargo run --locked -- <record|check>".into());
    }
    env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    let current = snapshot()?;
    if action.as_deref() == Some("record") {
        fs::write(RECORD, &current)?;
        println!(
            "Recorded {} files in {RECORD}. Stage it with the release.",
            current.lines().count()
        );
        return Ok(());
    }

    if git(&["ls-files", "--", RECORD])?.is_empty() {
        return Err(format!(
            "Stage {RECORD}. If it does not exist, run record after completing native checks."
        )
        .into());
    }
    // Read the index so an updated but unstaged record cannot pass a release check.
    let previous = git(&["show", &format!(":{RECORD}")])?;
    if previous != current {
        return Err(format!("The staged release record is out of date:\n  {}\nRepeat the affected checks, then record and stage the new results.", differences(&previous, &current)).into());
    }
    println!(
        "Verified {} staged files against {RECORD}.",
        current.lines().count()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
