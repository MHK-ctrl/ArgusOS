# User guide — Neural Search

Neural Search finds files by **what they contain**, not only by name. It is plain lexical search (SQLite FTS5) with
honest excerpts; semantic ranking is not enabled in this version.

## Approve a folder

1. Open **Neural Search**.
2. Press **Approve folder** and pick a directory.
3. Press **Index now** (or **Re-index all**).

Only approved folders are ever read. Do not approve `$HOME`: pick `~/Documents/notes`, a project directory, a research
folder. Removing a folder deletes its index entries; the files themselves are untouched.

## What is indexed

| Indexed as text | Indexed by name only | Never indexed |
|---|---|---|
| `.md`, `.txt`, code, config, `.csv`, `.json`, `.yaml`, `.html`, `.css`, `.tex` … | PDF, Office documents, images, archives, media, binaries | `.env`, keys/certs, `.ssh`, `.aws`, `.gnupg`, `node_modules`, `target`, `dist`, build caches, hidden paths (unless enabled) |

For “name only” files the result row says so and the preview explains why. ArgusOS never pretends to have read a PDF.

## Searching

- Type words, not syntax: `database optimisation notes` or a full question.
- The query runs as an exact **AND** first, then as an **OR** over meaningful terms, then as a filename match.
- Matches are highlighted inside the excerpt (rendered as text, never HTML).
- The preview shows the absolute path, size, modification time and extracted text; **Reveal in Finder** opens the real
  file, **Copy path** puts it on the clipboard.

## Maintenance

- While indexing runs, the folder row shows real counts (scanned / added / skipped), throttled to avoid flooding
  the UI. There is no percentage: the total eligible-file count is not known until the walk ends.
- **Index now** re-scans one folder incrementally: unchanged files (same size and mtime) are skipped.
- **Re-index all** does the same for every enabled folder, sequentially in the background.
- Deleted files disappear from results on the next scan.
- Index size for a 2.4 MB Markdown corpus is about 2.2 MB (FTS5 duplicates tokenised text).

## Privacy

Search is local SQL. No query, path or excerpt is sent anywhere. The Activity log records the query text and hit
count, not document contents.
