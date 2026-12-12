use std::path::Path;

/// Directory names that are never walked, even inside an approved folder.
/// This list is intentionally conservative: it is about *wasted work and
/// secrets*, not about hiding user documents.
const SKIP_DIRS: &[&str] = &[
    "node_modules",
    "bower_components",
    "target",
    ".git",
    ".hg",
    ".svn",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".turbo",
    ".cache",
    "__pycache__",
    ".venv",
    "venv",
    "env",
    "site-packages",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    "coverage",
    ".terraform",
    "Pods",
    "DerivedData",
    ".gradle",
    ".idea",
    ".vscode",
    ".DS_Store",
    ".Trash",
    "Caches",
    ".playwright-mcp",
    ".tmp",
];

/// Extensions that are never read as text (they may still be indexed by name).
const BINARY_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "tiff", "heic", "ico", "svgz", "mp3", "mp4", "mov",
    "wav", "flac", "m4a", "zip", "tar", "gz", "bz2", "xz", "7z", "rar", "dmg", "iso", "exe", "dll",
    "so", "dylib", "o", "a", "class", "jar", "wasm", "pdf", "doc", "docx", "xls", "xlsx", "ppt",
    "pptx", "key", "pages", "numbers", "sqlite", "sqlite3", "db", "bin", "pkg", "ttf", "otf",
    "woff", "woff2", "blend", "psd", "sketch", "fig", "3dm", "step", "stl", "obj",
];

/// Extensions we genuinely know how to read as UTF-8 text.
const TEXT_EXTS: &[&str] = &[
    "md",
    "markdown",
    "txt",
    "text",
    "rst",
    "org",
    "adoc",
    "csv",
    "tsv",
    "json",
    "jsonl",
    "yaml",
    "yml",
    "toml",
    "ini",
    "cfg",
    "conf",
    "env.example",
    "rs",
    "ts",
    "tsx",
    "js",
    "jsx",
    "mjs",
    "cjs",
    "py",
    "rb",
    "go",
    "java",
    "kt",
    "kts",
    "swift",
    "c",
    "h",
    "cc",
    "cpp",
    "hpp",
    "cs",
    "php",
    "pl",
    "lua",
    "sh",
    "bash",
    "zsh",
    "fish",
    "sql",
    "graphql",
    "gql",
    "html",
    "htm",
    "css",
    "scss",
    "sass",
    "less",
    "vue",
    "svelte",
    "astro",
    "xml",
    "plist",
    "tex",
    "bib",
    "r",
    "jl",
    "ex",
    "exs",
    "erl",
    "hs",
    "ml",
    "nim",
    "zig",
    "dart",
    "gradle",
    "properties",
    "lock",
    "gitignore",
    "dockerfile",
    "makefile",
    "mk",
];

pub fn should_skip_dir(name: &str) -> bool {
    SKIP_DIRS.iter().any(|d| d.eq_ignore_ascii_case(name))
}

/// Determine whether a file's content can be read as text.
pub fn is_text_ext(ext: &str) -> bool {
    let ext = ext.to_ascii_lowercase();
    TEXT_EXTS.iter().any(|e| *e == ext)
}

pub fn is_binary_ext(ext: &str) -> bool {
    let ext = ext.to_ascii_lowercase();
    BINARY_EXTS.iter().any(|e| *e == ext)
}

/// Read a `.gitignore` in `dir` and return its simple patterns.
///
/// This is a **partial** implementation: it supports literal names, `*.ext`
/// suffixes, `dir/` prefixes and `!negation` is ignored (a negated pattern that
/// re-includes something is treated as still ignored, which is the safe side).
/// It is documented as partial rather than pretending to be a full gitignore
/// engine.
pub fn read_gitignore(dir: &Path) -> Vec<String> {
    let path = dir.join(".gitignore");
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with('!'))
        .map(|line| {
            line.trim_end_matches('/')
                .trim_start_matches("./")
                .to_string()
        })
        .collect()
}

/// Match a *file name* against a simple gitignore pattern.
pub fn matches_gitignore(name: &str, rel_path: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|pattern| {
        if let Some(suffix) = pattern.strip_prefix("*.") {
            name.to_ascii_lowercase()
                .ends_with(&format!(".{}", suffix.to_ascii_lowercase()))
        } else if pattern.contains('/') {
            rel_path == pattern || rel_path.starts_with(&format!("{pattern}/"))
        } else {
            name == pattern
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_build_dirs_are_skipped() {
        for dir in [
            "node_modules",
            "target",
            ".git",
            "dist",
            "__pycache__",
            "Caches",
        ] {
            assert!(should_skip_dir(dir), "{dir} must be skipped");
        }
        assert!(!should_skip_dir("Documents"));
    }

    #[test]
    fn ext_classification() {
        assert!(is_text_ext("md"));
        assert!(is_text_ext("RS"));
        assert!(is_binary_ext("pdf"));
        assert!(!is_text_ext("pdf"));
        assert!(!is_binary_ext("md"));
    }

    #[test]
    fn simple_gitignore_patterns() {
        let patterns = vec![
            "*.log".to_string(),
            "secret.txt".to_string(),
            "tmp".to_string(),
        ];
        assert!(matches_gitignore("debug.log", "logs/debug.log", &patterns));
        assert!(matches_gitignore("secret.txt", "secret.txt", &patterns));
        assert!(matches_gitignore("tmp", "tmp", &patterns));
        assert!(!matches_gitignore("notes.md", "notes.md", &patterns));
    }
}
