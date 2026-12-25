//! The lines a change touched, written apart from the file around them.
//!
//! cleave and the model judge a file as a whole, so what surrounds a change
//! decides how it reads. A 7 KB implant prepended to a 3.6 MB bundle is a
//! sliver of the bundle's features, and a context rule that recognizes the
//! bundle — a VS Code extension, a vendored MIME table — suppresses the
//! implant's traits along with the bundle's own. Read on their own, the
//! changed lines are judged on what they do.
//!
//! Each side keeps its file's line numbering: unchanged lines are blanked, not
//! dropped, so evidence found in the changed lines points at the real line.
//! The file keeps its artifact-relative path too, so a repository's own
//! `test/` directory still reads as tests; only where the analyst stored the
//! artifact is left behind.
//!
//! The same changes are also written as unified diffs, one each way. cleave
//! reads a diff as one change to many files: every file in its own language,
//! only for what its added lines do, and then all of them together, so
//! behaviors spread thinly over several files are seen side by side.

use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use similar::ChangeTag;

use crate::analysis::Pair;

/// Bounds what a diff holds in memory: both sides and their blanked copies.
const MAX_BYTES: u64 = 32 << 20;
/// The longest unchanged first line kept as a preamble. A minified bundle's
/// first line can be the whole program, which is not a preamble.
const PREAMBLE: usize = 120;
/// Myers diff is O(ND). Past this it settles for coarser hunks, which only
/// widens them toward the whole file already analyzed.
const TIMEOUT: Duration = Duration::from_secs(2);
/// Where one diff ends and the next begins. cleave reads a bounded part of a
/// diff, so a change is not left to fit in one: a release could otherwise hide
/// a file behind hundreds of others. Both stay well under cleave's limits.
const PATCH_FILES: usize = 200;
const PATCH_BYTES: usize = 4 << 20;
/// The longest file shown whole in a diff, because it is new or mostly
/// rewritten. Such a file is already judged as a file; it joins the diff to be
/// read beside the rest of the change. Rebuilt bundles would only crowd it out.
const WHOLE_FILE_BYTES: usize = 64 << 10;

/// The changed lines of a comparison's pairs, written to a scratch directory
/// that lives as long as this does.
#[derive(Debug, Default)]
pub(crate) struct ChangedLines {
    dir: Option<tempfile::TempDir>,
    /// By the index of the pair they were read from.
    ///
    /// A side is present when its changed lines are a minority of its file:
    /// when they are most of it, the file around them is mostly the change
    /// itself, and reading them apart adds nothing.
    entries: Vec<(usize, Pair)>,
    /// The files the change adds lines to, new files included, as unified diffs.
    patches: Vec<Patch>,
}

/// Some of the changed files as a unified diff, and the diff that undoes it.
#[derive(Debug, Default)]
struct Patch {
    files: usize,
    forward: String,
    reverse: String,
}

impl Patch {
    fn is_full(&self) -> bool {
        self.files >= PATCH_FILES || self.forward.len().max(self.reverse.len()) >= PATCH_BYTES
    }

    fn push(&mut self, label: &str, old: &str, new: &str) {
        // The name sits on a line of its own, so it must not end that line.
        let name = crate::printable(&relative(label).to_string_lossy());
        let (from, to) = (format!("a/{name}"), format!("b/{name}"));
        for (out, old, new) in [(&mut self.forward, old, new), (&mut self.reverse, new, old)] {
            let diff = similar::TextDiff::configure()
                .timeout(TIMEOUT)
                .diff_lines(old, new);
            out.push_str(&diff.unified_diff().header(&from, &to).to_string());
        }
        self.files += 1;
    }

    /// Write both directions under `root`: `old` undoes what `new` does.
    fn write(&self, root: &Path) -> std::io::Result<Pair> {
        let write = |side: &str, text: &str| {
            let dir = root.join(side);
            std::fs::create_dir_all(&dir)?;
            let path = dir.join("change.patch");
            std::fs::write(&path, text)?;
            Ok::<_, std::io::Error>(path)
        };
        Ok(Pair {
            label: "change.patch".to_owned(),
            old: Some(write("old", &self.reverse)?),
            new: Some(write("new", &self.forward)?),
        })
    }
}

impl ChangedLines {
    /// Read every text pair's changed lines. A pair that cannot be diffed by
    /// line — a side missing, unreadable, too large, or not text — or whose
    /// change is most of its file has none, though a short new file still joins
    /// the diffs. An archive pair is not text; its members are added one by one
    /// with [`add`](Self::add).
    pub(crate) fn extract(pairs: &[Pair]) -> Self {
        let mut out = Self::default();
        for (index, pair) in pairs.iter().enumerate() {
            let read = |path: &Path| -> Option<Vec<u8>> {
                (std::fs::metadata(path).ok()?.len() <= MAX_BYTES)
                    .then(|| std::fs::read(path).ok())
                    .flatten()
            };
            let Some(new) = pair.new.as_deref().and_then(read) else {
                continue;
            };
            match pair.old.as_deref() {
                Some(old) => {
                    if let Some(old) = read(old) {
                        out.add(index, &pair.label, &old, &new);
                    }
                }
                None => {
                    if let Some(new) = text(&new) {
                        out.show_whole(&pair.label, "", new);
                    }
                }
            }
        }
        out
    }

    /// Read the changed lines of one file of `pairs[index]` — the pair itself,
    /// or a member of the archive it compares — named `label` by its
    /// artifact-relative path.
    pub(crate) fn add(&mut self, index: usize, label: &str, old: &[u8], new: &[u8]) {
        let (Some(old), Some(new)) = (text(old), text(new)) else {
            return;
        };
        let Some(blanked) = Blanked::between(old, new) else {
            self.show_whole(label, old, new);
            return;
        };
        log::debug!(
            "changed lines: {label}: {} of {} bytes removed, {} of {} added",
            blanked.removed,
            old.len(),
            blanked.added,
            new.len(),
        );
        // One directory per entry: an archive's members share their pair.
        let entry = self.entries.len().to_string();
        let Some(root) = self.scratch(label).map(|dir| dir.join(entry)) else {
            return;
        };
        match blanked.write(&root, label, old.len(), new.len()) {
            Ok(pair) => {
                if pair.new.is_some() {
                    self.show(label, old, new);
                }
                self.entries.push((index, pair));
            }
            Err(e) => log::warn!("changed lines of {label} not written: {e}"),
        }
    }

    /// The scratch directory, made when the first change needs it.
    fn scratch(&mut self, label: &str) -> Option<&Path> {
        if self.dir.is_none() {
            self.dir = tempfile::Builder::new()
                .prefix("isomer-")
                .tempdir()
                .inspect_err(|e| {
                    log::warn!("changed lines of {label} not analyzed: no scratch directory: {e}");
                })
                .ok();
        }
        self.dir.as_ref().map(tempfile::TempDir::path)
    }

    /// Show a file that is new or mostly rewritten in the diffs, if it is short.
    fn show_whole(&mut self, label: &str, old: &str, new: &str) {
        if old != new && new.len() <= WHOLE_FILE_BYTES && self.scratch(label).is_some() {
            self.show(label, old, new);
        }
    }

    /// Put one file's change in the last diff, or in a new one when it is full.
    fn show(&mut self, label: &str, old: &str, new: &str) {
        if self.patches.last().is_none_or(Patch::is_full) {
            self.patches.push(Patch::default());
        }
        if let Some(patch) = self.patches.last_mut() {
            patch.push(label, old, new);
        }
    }

    /// The changed-lines pairs read from `pairs[index]`: the file's own, or
    /// one per changed member of the archive it compares.
    pub(crate) fn of(&self, index: usize) -> impl Iterator<Item = &Pair> {
        self.entries
            .iter()
            .filter(move |(i, _)| *i == index)
            .map(|(_, pair)| pair)
    }

    /// Every changed-lines pair.
    pub(crate) fn pairs(&self) -> impl Iterator<Item = &Pair> {
        self.entries.iter().map(|(_, pair)| pair)
    }

    /// The change as unified diffs, each beside the one that undoes it: what
    /// the first shows and the second does not, the added lines gained over
    /// the lines they replaced.
    pub(crate) fn patches(&self) -> Vec<Pair> {
        let Some(dir) = &self.dir else {
            return Vec::new();
        };
        self.patches
            .iter()
            .enumerate()
            .filter_map(|(n, patch)| {
                patch
                    .write(&dir.path().join(format!("patch-{n}")))
                    .inspect_err(|e| log::warn!("change not analyzed as a patch: {e}"))
                    .ok()
            })
            .collect()
    }
}

/// Bytes as text that can be diffed by line: bounded, UTF-8, and free of NUL,
/// which text does not carry but an uncompressed archive of text files does.
fn text(bytes: &[u8]) -> Option<&str> {
    if bytes.len() as u64 > MAX_BYTES || bytes.contains(&0) {
        return None;
    }
    std::str::from_utf8(bytes).ok()
}

/// Both sides of a change with every unchanged line blanked, so each keeps its
/// file's line numbering.
#[derive(Debug, Default, PartialEq, Eq)]
struct Blanked {
    old: String,
    new: String,
    /// Bytes of changed lines on each side.
    removed: usize,
    added: usize,
}

impl Blanked {
    /// `None` when neither side's changed lines are a minority of its file.
    fn between(old: &str, new: &str) -> Option<Self> {
        let diff = similar::TextDiff::configure()
            .timeout(TIMEOUT)
            .diff_lines(old, new);
        let mut out = Self::default();
        for change in diff.iter_all_changes() {
            let line = change.value();
            match change.tag() {
                // A file's first line can decide how the rest is read —
                // `<?php`, a shebang, `'use strict'` — so a short one is kept.
                ChangeTag::Equal if change.new_index() == Some(0) && line.len() <= PREAMBLE => {
                    out.old.push_str(line);
                    out.new.push_str(line);
                }
                ChangeTag::Equal => {
                    let blank = if line.ends_with('\n') { "\n" } else { "" };
                    out.old.push_str(blank);
                    out.new.push_str(blank);
                }
                ChangeTag::Delete => {
                    out.old.push_str(line);
                    out.removed += line.len();
                }
                ChangeTag::Insert => {
                    out.new.push_str(line);
                    out.added += line.len();
                }
            }
        }
        (minority(out.removed, old.len()) || minority(out.added, new.len())).then_some(out)
    }

    /// Write both sides under `root`, at the pair's artifact-relative path.
    fn write(
        self,
        root: &Path,
        label: &str,
        old_len: usize,
        new_len: usize,
    ) -> std::io::Result<Pair> {
        let relative = relative(label);
        let write = |side: &str, text: &str, changed: usize, whole: usize| {
            if !minority(changed, whole) {
                return Ok(None);
            }
            let path = root.join(side).join(&relative);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, text)?;
            Ok::<_, std::io::Error>(Some(path))
        };
        Ok(Pair {
            label: label.to_owned(),
            old: write("old", &self.old, self.removed, old_len)?,
            new: write("new", &self.new, self.added, new_len)?,
        })
    }
}

/// Whether `changed` bytes are some, but at most half, of a `whole`-byte file.
fn minority(changed: usize, whole: usize) -> bool {
    changed > 0 && changed <= whole / 2
}

/// `label` as a relative path that stays under the directory it is joined to.
/// Labels come from the artifact, so `..`, roots and prefixes are dropped
/// rather than trusted.
fn relative(label: &str) -> PathBuf {
    let path: PathBuf = Path::new(label)
        .components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    if path.as_os_str().is_empty() {
        PathBuf::from("file")
    } else {
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_lines_are_blanked_so_numbering_survives() {
        let blanked = Blanked::between("a\nb\nc\nd\ne\n", "implant\na\nb\nc\nd\ne\n")
            .expect("one added line is a minority");
        assert_eq!(blanked.new, "implant\n\n\n\n\n\n");
        assert_eq!(blanked.old, "\n\n\n\n\n");
        assert_eq!((blanked.removed, blanked.added), (0, 8));

        let blanked = Blanked::between("a\nb\nc\nd\n", "a\nB\nc\nd\n").expect("minority");
        // The unchanged first line is short, so it is kept as a preamble.
        assert_eq!(blanked.old, "a\nb\n\n\n");
        assert_eq!(blanked.new, "a\nB\n\n\n");
    }

    #[test]
    fn a_short_first_line_is_kept_so_the_language_still_reads() {
        let blanked = Blanked::between("<?php\na\nb\nc\nd\n", "<?php\na\nb\nc\nd\n$m[1]($m[2]);\n")
            .expect("minority");
        assert_eq!(blanked.new, "<?php\n\n\n\n\n$m[1]($m[2]);\n");
        assert_eq!(blanked.old, "<?php\n\n\n\n\n");
        // The preamble is context, not change.
        assert_eq!(blanked.added, "$m[1]($m[2]);\n".len());
        // A first line that is the program is not a preamble.
        let bundle = format!("{}\n", "x".repeat(PREAMBLE + 1));
        let blanked = Blanked::between(
            &format!("{bundle}a\nb\nc\n"),
            &format!("{bundle}a\nb\nc\nd\n"),
        )
        .expect("minority");
        assert!(blanked.new.starts_with("\n\n\n\n"));
    }

    #[test]
    fn a_change_that_is_most_of_its_file_is_left_to_the_whole_file() {
        assert_eq!(Blanked::between("a\nb\n", "a\nb\n"), None);
        // A single-line file that changed at all changed entirely.
        assert_eq!(Blanked::between("old", "new"), None);
        assert_eq!(Blanked::between("a\nb\n", "x\ny\n"), None);
    }

    #[test]
    fn labels_cannot_leave_the_scratch_directory() {
        assert_eq!(
            relative("test/fixture.js"),
            PathBuf::from("test/fixture.js")
        );
        assert_eq!(relative("../../etc/passwd"), PathBuf::from("etc/passwd"));
        assert_eq!(relative("/abs/path.js"), PathBuf::from("abs/path.js"));
        assert_eq!(relative(".."), PathBuf::from("file"));
    }

    #[test]
    fn only_minority_sides_are_read_on_their_own() {
        let dir = tempfile::tempdir().expect("tempdir");
        let old = "a\nb\nc\nd\n";
        let new = "a\nb\nc\nd\nimplant\n";
        let pair = Blanked::between(old, new)
            .expect("minority")
            .write(dir.path(), "pkg/index.js", old.len(), new.len())
            .expect("written");
        assert_eq!(pair.old, None, "nothing was removed");
        let added = pair.new.expect("the addition is a minority");
        assert!(added.ends_with("new/pkg/index.js"));
        // Both sides keep the short first line as a preamble.
        assert_eq!(
            std::fs::read_to_string(added).ok().as_deref(),
            Some("a\n\n\n\nimplant\n")
        );
    }

    #[test]
    fn the_change_is_written_as_one_patch_each_way() {
        let mut changed = ChangedLines::default();
        changed.add(0, "src/a.js", b"1\n2\n3\n4\n", b"1\n2\n3\n4\none\n");
        changed.add(0, "x\n+++ b/y", b"1\n2\n3\n4\n", b"1\n2\n3\n4\ntwo\n");
        // Rewritten: no changed lines of its own, but part of the change.
        changed.add(0, "src/c.js", b"1\n", b"2\n");
        assert_eq!(changed.pairs().count(), 2);
        let patches = changed.patches();
        let [patch] = patches.as_slice() else {
            panic!("one patch, not {patches:?}");
        };
        let read = |path: &Option<PathBuf>| {
            std::fs::read_to_string(path.as_deref().expect("written")).expect("readable")
        };
        let hunk = "@@ -2,3 +2,4 @@\n 2\n 3\n 4\n";
        assert_eq!(
            read(&patch.new),
            format!(
                "--- a/src/a.js\n+++ b/src/a.js\n{hunk}+one\n\
                 --- a/x·+++ b/y\n+++ b/x·+++ b/y\n{hunk}+two\n\
                 --- a/src/c.js\n+++ b/src/c.js\n@@ -1 +1 @@\n-1\n+2\n"
            )
        );
        assert!(read(&patch.old).contains("\n-one\n"));
    }

    #[test]
    fn a_short_new_file_joins_the_patch() {
        let dir = tempfile::tempdir().expect("scratch");
        let file = |name: &str, len: usize| {
            let path = dir.path().join(name);
            std::fs::write(&path, "x\n".repeat(len / 2)).expect("written");
            Pair {
                label: name.to_owned(),
                old: None,
                new: Some(path),
            }
        };
        let short = file("short.sh", 4);
        let bundle = file("bundle.js", WHOLE_FILE_BYTES + 2);
        assert!(
            ChangedLines::extract(std::slice::from_ref(&bundle))
                .patches()
                .is_empty()
        );
        let changed = ChangedLines::extract(&[short, bundle]);
        assert_eq!(changed.pairs().count(), 0);
        let patches = changed.patches();
        let new = patches[0].new.as_deref().expect("written");
        assert_eq!(
            std::fs::read_to_string(new).expect("readable"),
            "--- a/short.sh\n+++ b/short.sh\n@@ -0,0 +1,2 @@\n+x\n+x\n"
        );
    }

    #[test]
    fn a_large_change_is_split_over_patches() {
        let mut changed = ChangedLines::default();
        for n in 0..=PATCH_FILES {
            changed.add(0, &format!("{n}.js"), b"1\n2\n3\n", b"1\n2\n3\nx\n");
        }
        assert_eq!(changed.patches().len(), 2);
    }
}
