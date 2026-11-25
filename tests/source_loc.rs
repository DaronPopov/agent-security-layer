use std::fs;
use std::io;
use std::path::Path;

const LIMIT: usize = 200;

fn physical_lines(bytes: &[u8]) -> usize {
    let newlines = bytes.iter().filter(|&&byte| byte == b'\n').count();
    newlines + usize::from(bytes.last().is_some_and(|&byte| byte != b'\n'))
}

fn exceeds_limit(lines: usize) -> bool {
    lines > LIMIT
}

fn source_extension(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        matches!(
            extension.to_str(),
            Some(
                "rs" | "sh"
                    | "bash"
                    | "zsh"
                    | "fish"
                    | "ps1"
                    | "bat"
                    | "cmd"
                    | "py"
                    | "rb"
                    | "pl"
                    | "jq"
                    | "js"
                    | "mjs"
                    | "cjs"
                    | "ts"
                    | "tsx"
                    | "jsx"
                    | "lua"
                    | "go"
                    | "c"
                    | "h"
                    | "cc"
                    | "cpp"
                    | "hpp"
                    | "zig"
                    | "java"
                    | "mk"
            )
        )
    })
}

fn source_files(root: &Path, directory: &Path, files: &mut Vec<(usize, String)>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        let relative = path.strip_prefix(root).expect("path under repository root");
        if kind.is_dir() {
            if !matches!(
                relative.to_str(),
                Some(".git" | "target" | "foreign-repos" | "vendor" | "container/batch/target")
            ) {
                source_files(root, &path, files)?;
            }
        } else if kind.is_file() && relative != Path::new(".git") {
            let workflow = relative.starts_with(".github")
                && path.extension().is_some_and(|e| e == "yml" || e == "yaml");
            let makefile = matches!(entry.file_name().to_str(), Some("Makefile" | "Dockerfile"));
            if workflow || makefile || source_extension(&path) || path.extension().is_none() {
                let bytes = fs::read(&path).map_err(|error| {
                    io::Error::new(error.kind(), format!("{}: {error}", relative.display()))
                })?;
                if workflow || makefile || source_extension(&path) || bytes.starts_with(b"#!") {
                    files.push((physical_lines(&bytes), relative.display().to_string()));
                }
            }
        }
    }
    Ok(())
}

#[test]
fn repository_source_files_within_limit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    source_files(root, root, &mut files).expect("scan repository source");
    files.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    let mut violations = Vec::new();
    for (lines, path) in files {
        println!("{lines:>3} {path}");
        if exceeds_limit(lines) {
            violations.push(format!("{path}: {lines} lines"));
        }
    }
    assert!(
        violations.is_empty(),
        "source files over {LIMIT} lines:\n{}",
        violations.join("\n")
    );
}

#[test]
fn accepts_199_lines() {
    assert!(!exceeds_limit(physical_lines(&b"\n".repeat(199))));
}

#[test]
fn accepts_200_lines() {
    assert!(!exceeds_limit(physical_lines(&b"\r\n".repeat(200))));
}

#[test]
fn rejects_201_lines_even_without_final_newline() {
    let mut bytes = b"\n".repeat(200);
    bytes.push(b'x');
    assert!(exceeds_limit(physical_lines(&bytes)));
}

#[test]
fn unsafe_lint_overrides_are_local_to_the_abi() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    source_files(root, &root.join("src"), &mut files).expect("read Rust modules");
    for (_, path) in files {
        let code = fs::read_to_string(root.join(&path)).expect("read Rust source");
        let overrides = code.matches("#[allow(unsafe_code)]").count();
        let expected = match path.as_str() {
            "src/native/resource.rs" => 2,
            "src/native/mod.rs" => 7,
            _ => 0,
        };
        assert_eq!(overrides, expected, "{path}");
    }
}
