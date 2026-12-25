//! Getting the RTL onto this machine.
//!
//! The corpus is *described* in-repo and *stored* nowhere: `bench/*` is gitignored
//! precisely so that third-party RTL, under each upstream's own licence, is never
//! redistributed by this project. What ships is the pinned SHA, so the design a
//! number was measured against can always be reconstructed exactly.

use crate::{Origin, Workload, CORPUS};
use std::path::{Component, Path, PathBuf};

/// What is on disk at a row's clone path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloneState {
    /// Nothing there: `fetch --run` clones it.
    Missing,
    /// A checkout whose `HEAD` resolves to the pinned SHA and which holds every file the
    /// row lists inside it.
    Present,
    /// Something is there, but not that checkout: a clone whose fetch, cone or checkout
    /// failed half-way, another commit, or a cone that misses a listed file. Treating
    /// it as present would print "already present" on every later `fetch --run` while
    /// `run` grades the row `absent`. `fetch --run` removes it and clones again, unless
    /// it holds local changes or commits ([`clear_stale`]); the string says why.
    Stale(String),
}

/// One clone command, ready to print or run.
pub struct FetchStep {
    pub name: &'static str,
    pub repo: &'static str,
    pub sha: &'static str,
    pub license: &'static str,
    pub dest: String,
    pub state: CloneState,
    /// Directories to check out instead of the whole tree; empty for all of it.
    pub sparse: &'static [&'static str],
    /// A first-party script to run after the clone, if the workload has one.
    ///
    /// One workload needs it today: `biriscv` runs on an image extracted from
    /// upstream's own `test.elf`, which makes the image third-party content. Rather
    /// than commit it, `prepare.sh` regenerates it from the pinned checkout.
    pub prepare: Option<String>,
}

/// What would have to be cloned for the corpus to be complete here.
///
/// Returned rather than executed: cloning the upstream repositories is a side effect on
/// the user's disk and their network, so the default is to show the plan and let
/// `fetch --run` carry it out.
pub fn plan_fetch(root: &Path) -> Vec<FetchStep> {
    CORPUS
        .iter()
        .filter_map(|w: &Workload| match w.origin {
            Origin::FirstParty => None,
            Origin::Upstream {
                repo,
                sha,
                license,
                sparse,
            } => {
                let dest = format!("bench/{}/src", w.root);
                let prep = format!("bench/{}/prepare.sh", w.root);
                Some(FetchStep {
                    name: w.name,
                    repo,
                    sha,
                    license,
                    state: clone_state(root, w, sha),
                    sparse,
                    prepare: root.join(&prep).is_file().then_some(prep),
                    dest,
                })
            }
        })
        .collect()
}

/// Whether `bench/<root>/src` holds the pinned checkout of `w`: its `HEAD` resolves to
/// `sha` ([`resolve_head`]), and every file of `w.files` and `w.data` that lies inside the
/// clone exists. Files outside the clone (the testbench, a `prepare.sh` product) are not
/// this check's business. The listed-file check is what still marks a clone whose
/// checkout never ran stale when the remote's default branch happens to be the pin.
pub fn clone_state(root: &Path, w: &Workload, sha: &str) -> CloneState {
    checkout_state(&root.join("bench").join(w.root).join("src"), w, sha)
}

/// [`clone_state`] of a clone that sits at `dest`: [`clear_stale`] renames it aside
/// before it measures it for the last time.
fn checkout_state(dest: &Path, w: &Workload, sha: &str) -> CloneState {
    if !dest.exists() {
        return CloneState::Missing;
    }
    let head = match resolve_head(&dest.join(".git")) {
        Ok(h) => h,
        Err(why) => return CloneState::Stale(why),
    };
    if head != sha {
        return CloneState::Stale(format!("HEAD resolves to {head}, not the pinned {sha}"));
    }
    let clone = Path::new(w.root).join("src");
    for f in w.files.iter().chain(w.data) {
        // `bench/<dir>/<f>` with `..` resolved: darkriscv runs inside its clone.
        let mut p = PathBuf::new();
        for c in Path::new(w.dir).join(f).components() {
            match c {
                Component::ParentDir => {
                    p.pop();
                }
                Component::CurDir => {}
                c => p.push(c),
            }
        }
        if let Ok(inside) = p.strip_prefix(&clone) {
            if !dest.join(inside).is_file() {
                return CloneState::Stale(format!("listed file {f} is missing"));
            }
        }
    }
    CloneState::Present
}

/// The commit a clone's `HEAD` names: read from the files git keeps ([`read_head`]), and
/// asked of git where those files do not give a commit. A clone in the reftable format
/// (its `.git/HEAD` is the stub `ref: refs/heads/.invalid`), a branch that is itself a
/// `ref:`, and a worktree, whose `.git` is a file, are sound checkouts the files alone
/// cannot resolve. The error is the one the files gave.
pub fn resolve_head(git: &Path) -> Result<String, String> {
    read_head(git).or_else(|why| {
        let asked = git_on(git)
            .args(["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])
            .output();
        match asked {
            Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().into()),
            _ => Err(why),
        }
    })
}

/// `git` on the repository at `git` and on no other: a broken one must fail, not resolve
/// to an enclosing checkout (a clone sits inside this repository), and the variables a
/// calling git (a hook) exports must not redirect it.
fn git_on(git: &Path) -> std::process::Command {
    let mut c = std::process::Command::new("git");
    for v in [
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_COMMON_DIR",
        "GIT_NAMESPACE",
    ] {
        c.env_remove(v);
    }
    c.arg("--git-dir").arg(git);
    c
}

/// Whether `s` is a full object name (SHA-1 or SHA-256).
fn is_object_name(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The commit `HEAD` names by the files git keeps, without running git: the SHA itself for a
/// detached `HEAD` (what `fetch --run` leaves), otherwise the target of `ref: <r>` — the
/// loose ref file `.git/<r>`, else the `<sha> <r>` line of `.git/packed-refs`. A clone made
/// by hand (`git clone` then `git checkout <sha>`, or a branch that was reset to the pin)
/// sits on a branch at the pin and must read present.
/// A `ref:` that resolves nowhere — a clone whose checkout never happened names a branch
/// it never created — is an error, and so is a target that is no object name.
fn read_head(git: &Path) -> Result<String, String> {
    let head = std::fs::read_to_string(git.join("HEAD"))
        .map_err(|e| format!("no readable .git/HEAD ({e})"))?;
    let head = head.trim();
    let Some(r) = head.strip_prefix("ref:").map(str::trim) else {
        return if is_object_name(head) {
            Ok(head.to_string())
        } else {
            Err(format!("HEAD holds {head:?}, which is no commit"))
        };
    };
    if let Ok(target) = std::fs::read_to_string(git.join(r)) {
        let target = target.trim();
        return if is_object_name(target) {
            Ok(target.to_string())
        } else {
            Err(format!("HEAD names {r}, which holds {target:?}"))
        };
    }
    if let Ok(packed) = std::fs::read_to_string(git.join("packed-refs")) {
        for line in packed.lines() {
            if line.starts_with('#') || line.starts_with('^') {
                continue;
            }
            if let Some((target, name)) = line.split_once(' ') {
                if name.trim() == r {
                    return Ok(target.to_string());
                }
            }
        }
    }
    Err(format!("HEAD names {r}, which does not resolve"))
}

/// Whether a manifest root is one plain path component: no separator, no `.` or `..`,
/// not absolute, no whitespace. Only then is `bench/<root>/src` a directory of its own
/// that [`clear_stale`] may remove.
pub fn root_is_plain(r: &str) -> bool {
    let mut c = Path::new(r).components();
    matches!((c.next(), c.next()), (Some(Component::Normal(_)), None))
        && !r.contains(['/', '\\'])
        && !r.contains(char::is_whitespace)
}

/// Remove a stale clone of `w` so that the plan's `git clone` can run. Returns whether
/// anything was removed: a missing or present clone is left alone.
///
/// The path is rebuilt here from the row's root, which must be one plain component, and
/// the state is measured here again, so a plan computed earlier cannot delete a clone that
/// has since become the pinned one. A clone that may hold someone's work ([`local_work`])
/// makes this an error and nothing is removed: `fetch --run` fails for that row instead.
///
/// The removal renames the clone to `src.removing-<pid>` beside it and measures it once
/// more there, where nothing that works by the clone's path can still change it; if the
/// answer is different it is renamed back.
pub fn clear_stale(root: &Path, w: &Workload, sha: &str) -> Result<bool, String> {
    clear_stale_with(root, w, sha, || {})
}

/// [`clear_stale`], with `between` run after the first check and before the rename, which
/// is where a test puts what another process may do there.
fn clear_stale_with(
    root: &Path,
    w: &Workload,
    sha: &str,
    between: impl FnOnce(),
) -> Result<bool, String> {
    if !root_is_plain(w.root) {
        return Err(format!(
            "root {:?} is not one plain path component; nothing removed",
            w.root
        ));
    }
    let home = root.join("bench").join(w.root);
    let dest = home.join("src");
    let refuse = |why: String| format!("{} is stale {why}; nothing removed", dest.display());
    if !matches!(checkout_state(&dest, w, sha), CloneState::Stale(_)) {
        return Ok(false);
    }
    local_work(&dest).map_err(refuse)?;
    between();
    let aside = home.join(format!("src.removing-{}", std::process::id()));
    if aside.symlink_metadata().is_ok() {
        return Err(refuse(format!("and {} is in the way", aside.display())));
    }
    std::fs::rename(&dest, &aside).map_err(|e| refuse(format!("and cannot be renamed ({e})")))?;
    let again = match checkout_state(&aside, w, sha) {
        CloneState::Stale(_) => local_work(&aside).map(|()| true),
        _ => Ok(false),
    };
    if again != Ok(true) {
        std::fs::rename(&aside, &dest).map_err(|e| {
            format!(
                "{} changed while it was being removed and could not be renamed back ({e}); \
                 it is at {}",
                dest.display(),
                aside.display()
            )
        })?;
        return again.map_err(refuse);
    }
    std::fs::remove_dir_all(&aside)
        .map_err(|e| format!("cannot remove {}: {e}", aside.display()))?;
    Ok(true)
}

/// The file Finder leaves in every directory it shows; nobody's work.
const FINDER_FILE: &str = ".DS_Store";

/// `Ok` when removing the clone at `dest` loses nobody's work, else what it holds, or why
/// that cannot be told.
///
/// * Files: `git status` must run and list nothing but untracked `.DS_Store` files. What the
///   clone's own `.gitignore` covers is not listed (build products); what the user's global
///   ignore file covers is. A clone with nothing beside `.git` never got its checkout and is
///   not asked (every file of its `HEAD` would read deleted).
/// * Commits: everything `HEAD`, a branch or the stash reaches must be reachable from a
///   remote-tracking branch or from `FETCH_HEAD`, which is the pin `fetch --run` itself
///   fetched, on a remote branch or not. Tags are not asked: a clone also gets upstream's
///   tags of commits on no branch, and a tag does not tell whose it is. An empty folder and
///   a `.git` directory with no object in it, which a killed `git clone` leaves, have no
///   commit to lose, and git may not know them for a repository.
fn local_work(dest: &Path) -> Result<(), String> {
    let git = dest.join(".git");
    let entries = std::fs::read_dir(dest)
        .map_err(|e| format!("and cannot be read ({e})"))?
        .map(|e| e.map(|e| e.file_name()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("and cannot be read ({e})"))?;
    if entries.iter().any(|n| n != ".git" && n != FINDER_FILE) {
        // Spelled out, because a user's `status.showUntrackedFiles=no` or global ignore file
        // would hide files.
        let out = answer(
            "git status",
            git_on(&git).arg("--work-tree").arg(dest).args([
                "-c",
                "core.excludesFile=",
                "status",
                "--porcelain",
                "-z",
                "--ignored=no",
                "--untracked-files=all",
                "--ignore-submodules=none",
            ]),
        )?;
        let changes: Vec<&str> = out
            .split('\0')
            .filter(|c| !c.is_empty() && !is_finder_file(c))
            .take(5)
            .collect();
        if !changes.is_empty() {
            return Err(format!(
                "but has local changes ({}) — move it aside or remove it by hand",
                changes.join(", ")
            ));
        }
    }
    // By the path and not by the names listed: a disk may ignore case, and `.GIT` is one too.
    let no_git = git
        .symlink_metadata()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
    if no_git || (git.is_dir() && holds_no_file(&git.join("objects"))) {
        return Ok(());
    }
    let fetched = git_on(&git)
        .args(["rev-parse", "--verify", "--quiet", "FETCH_HEAD^{commit}"])
        .output()
        .is_ok_and(|o| o.status.success());
    let mut c = git_on(&git);
    c.args(["rev-list", "-n", "1", "--exclude=refs/tags/*", "--all"]);
    c.args(["--not", "--remotes"]);
    if fetched {
        c.arg("FETCH_HEAD");
    }
    let commit = answer("git rev-list", &mut c)?;
    if !commit.trim().is_empty() {
        return Err(format!(
            "but holds a commit that is on no remote branch ({}) — push it, move the clone \
             aside or remove it by hand",
            commit.trim()
        ));
    }
    Ok(())
}

/// Whether `path` is missing or a folder with nothing but folders in it. `false` for a link,
/// whose target may be away for now, and where the answer cannot be read.
fn holds_no_file(path: &Path) -> bool {
    match path.symlink_metadata() {
        Ok(m) if m.is_dir() => std::fs::read_dir(path)
            .is_ok_and(|mut l| l.all(|e| e.is_ok_and(|e| holds_no_file(&e.path())))),
        Ok(_) => false,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// Whether one `git status --porcelain -z` entry is an untracked `.DS_Store`.
fn is_finder_file(entry: &str) -> bool {
    entry
        .strip_prefix("?? ")
        .is_some_and(|p| p.rsplit('/').next() == Some(FINDER_FILE))
}

/// What a git command printed, or why there is no answer.
fn answer(name: &str, c: &mut std::process::Command) -> Result<String, String> {
    match c.output() {
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).into_owned()),
        Ok(o) => Err(format!(
            "and `{name}` failed ({}): {}",
            o.status,
            String::from_utf8_lossy(&o.stderr).trim()
        )),
        Err(e) => Err(format!("and `{name}` could not run ({e})")),
    }
}

impl FetchStep {
    /// A shell transcript rather than a spawned process: the reader can see what is
    /// about to touch their disk, and can run it by hand on a machine where this
    /// tool is not built.
    ///
    /// A sparse row narrows the checkout before anything is checked out, so the blobs
    /// outside its directories are never downloaded (the clone is `blob:none`).
    pub fn script(&self) -> String {
        let mut s = format!(
            "git clone --filter=blob:none --no-checkout {repo} {dest}\n",
            repo = self.repo,
            dest = self.dest,
        );
        if !self.sparse.is_empty() {
            s.push_str(&format!(
                "git -C {dest} sparse-checkout set --cone {dirs}\n",
                dest = self.dest,
                dirs = self.sparse.join(" "),
            ));
        }
        s.push_str(&format!(
            "git -C {dest} fetch --depth 1 origin {sha}\n\
             git -C {dest} checkout --detach {sha}",
            dest = self.dest,
            sha = self.sha,
        ));
        if let Some(prep) = &self.prepare {
            s.push_str(&format!("\nsh {prep}"));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(sparse: &'static [&'static str]) -> FetchStep {
        FetchStep {
            name: "w",
            repo: "https://example.invalid/r",
            sha: "0123456789abcdef0123456789abcdef01234567",
            license: "MIT",
            dest: "bench/w/src".into(),
            state: CloneState::Missing,
            sparse,
            prepare: None,
        }
    }

    /// The whole-tree recipe is the three lines every row used before sparse rows.
    #[test]
    fn a_whole_tree_row_clones_fetches_and_checks_out() {
        let lines: Vec<String> = step(&[]).script().lines().map(String::from).collect();
        assert_eq!(
            lines,
            [
                "git clone --filter=blob:none --no-checkout https://example.invalid/r bench/w/src",
                "git -C bench/w/src fetch --depth 1 origin 0123456789abcdef0123456789abcdef01234567",
                "git -C bench/w/src checkout --detach 0123456789abcdef0123456789abcdef01234567",
            ]
        );
    }

    /// A sparse row sets its cone after the blob-less clone and before the checkout,
    /// so only the blobs inside the cone are ever fetched.
    #[test]
    fn a_sparse_row_sets_its_cone_before_the_checkout() {
        let s = step(&["hw/a", "hw/b"]).script();
        let lines: Vec<&str> = s.lines().collect();
        assert_eq!(lines.len(), 4);
        assert_eq!(
            lines[1],
            "git -C bench/w/src sparse-checkout set --cone hw/a hw/b"
        );
        assert!(lines[0].starts_with("git clone --filter=blob:none --no-checkout "));
        assert!(lines[3].starts_with("git -C bench/w/src checkout --detach "));
    }

    /// Every manifest row's plan carries its own cone, and only a row that names one
    /// gets a sparse line.
    #[test]
    fn the_plan_carries_each_rows_cone() {
        for s in plan_fetch(Path::new("/nonexistent")) {
            let w = CORPUS.iter().find(|w| w.name == s.name).expect("row");
            let Origin::Upstream { sparse, .. } = w.origin else {
                panic!("{}: a first-party row in the fetch plan", w.name)
            };
            assert_eq!(s.sparse, sparse, "{}", w.name);
            assert_eq!(
                s.script().contains("sparse-checkout"),
                !sparse.is_empty(),
                "{}",
                w.name
            );
        }
    }

    const PIN: &str = "0123456789abcdef0123456789abcdef01234567";

    /// A throwaway repository root under the system temp directory, removed on drop.
    struct TempRoot(PathBuf);
    impl TempRoot {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir()
                .join(format!("corpus-runner-fetch-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).expect("temp root");
            TempRoot(p)
        }
        fn write(&self, rel: &str, text: &str) {
            let p = self.0.join(rel);
            std::fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
            std::fs::write(p, text).expect("write");
        }
    }
    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A row like `darkriscv`: it runs inside its clone and names one clone file through
    /// `..`, one directly, and a data file outside the clone that no check may demand.
    fn row() -> Workload {
        use crate::{Expect, Shape};
        Workload {
            name: "w",
            origin: Origin::Upstream {
                repo: "https://example.invalid/r",
                sha: PIN,
                license: "MIT",
                sparse: &[],
            },
            shape: Shape::Cpu,
            root: "w",
            dir: "w/src/sim",
            vita_args: &[],
            iverilog_args: &[],
            files: &["../../tb.v", "../rtl/a.v", "b.v"],
            data: &["../../prog.hex"],
            plusargs: &[],
            digest: "DIGEST=0",
            expect: Expect::Runs { exit: 0 },
            oracle: "iverilog 13.0",
            note: "",
        }
    }

    /// A negative control: its name, how it breaks a good checkout, and the reason the
    /// stale verdict must give.
    type Breakage = (&'static str, fn(&TempRoot), &'static str);

    fn good(t: &TempRoot) {
        t.write("bench/w/src/.git/HEAD", &format!("{PIN}\n"));
        t.write("bench/w/src/rtl/a.v", "");
        t.write("bench/w/src/sim/b.v", "");
    }

    #[test]
    fn a_checkout_at_the_pin_with_every_listed_file_is_present() {
        let t = TempRoot::new("present");
        assert_eq!(clone_state(&t.0, &row(), PIN), CloneState::Missing);
        good(&t);
        // tb.v and prog.hex sit outside the clone and are absent on purpose.
        assert_eq!(clone_state(&t.0, &row(), PIN), CloneState::Present);
    }

    /// A clone made by hand sits on a branch at the pin: `HEAD` is `ref: refs/heads/…`
    /// and the SHA is in the loose ref file or in `packed-refs`. Both read present.
    #[test]
    fn a_branch_head_that_resolves_to_the_pin_is_present() {
        let t = TempRoot::new("branch-loose");
        good(&t);
        t.write("bench/w/src/.git/HEAD", "ref: refs/heads/master\n");
        t.write("bench/w/src/.git/refs/heads/master", &format!("{PIN}\n"));
        assert_eq!(clone_state(&t.0, &row(), PIN), CloneState::Present);

        let t = TempRoot::new("branch-packed");
        good(&t);
        t.write("bench/w/src/.git/HEAD", "ref: refs/heads/main\n");
        t.write(
            "bench/w/src/.git/packed-refs",
            &format!(
                "# pack-refs with: peeled fully-peeled sorted\n\
                 ffffffffffffffffffffffffffffffffffffffff refs/heads/other\n\
                 {PIN} refs/heads/main\n\
                 ^eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\n"
            ),
        );
        assert_eq!(clone_state(&t.0, &row(), PIN), CloneState::Present);
    }

    /// Negative controls: each one breaks a single property of a good checkout, and each
    /// must read stale, so `fetch --run` re-clones instead of printing "already present".
    #[test]
    fn a_wrong_head_a_missing_file_or_no_checkout_is_stale() {
        let cases: [Breakage; 7] = [
            (
                "wrong-sha",
                |t| {
                    t.write(
                        "bench/w/src/.git/HEAD",
                        "ffffffffffffffffffffffffffffffffffffffff\n",
                    )
                },
                "resolves to ffffffffffffffffffffffffffffffffffffffff, not the pinned",
            ),
            (
                "no-commit",
                |t| t.write("bench/w/src/.git/HEAD", "0123456\n"),
                "HEAD holds \"0123456\", which is no commit",
            ),
            (
                "branch-at-another-sha",
                |t| {
                    t.write("bench/w/src/.git/HEAD", "ref: refs/heads/master\n");
                    t.write(
                        "bench/w/src/.git/refs/heads/master",
                        "ffffffffffffffffffffffffffffffffffffffff\n",
                    );
                },
                "not the pinned",
            ),
            (
                // A clone whose checkout never ran: HEAD names a branch with no ref file
                // and no packed-refs line.
                "never-checked-out",
                |t| t.write("bench/w/src/.git/HEAD", "ref: refs/heads/master\n"),
                "HEAD names refs/heads/master, which does not resolve",
            ),
            (
                "packed-refs-without-the-branch",
                |t| {
                    t.write("bench/w/src/.git/HEAD", "ref: refs/heads/master\n");
                    t.write(
                        "bench/w/src/.git/packed-refs",
                        &format!("{PIN} refs/remotes/origin/master\n"),
                    );
                },
                "does not resolve",
            ),
            (
                "missing-file",
                |t| std::fs::remove_file(t.0.join("bench/w/src/rtl/a.v")).expect("rm"),
                "../rtl/a.v is missing",
            ),
            (
                "no-git",
                |t| std::fs::remove_dir_all(t.0.join("bench/w/src/.git")).expect("rm"),
                "no readable .git/HEAD",
            ),
        ];
        for (tag, breaks, why) in cases {
            let t = TempRoot::new(tag);
            good(&t);
            assert_eq!(clone_state(&t.0, &row(), PIN), CloneState::Present, "{tag}");
            breaks(&t);
            match clone_state(&t.0, &row(), PIN) {
                CloneState::Stale(s) => assert!(s.contains(why), "{tag}: {s}"),
                other => panic!("{tag}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_root_must_be_one_plain_component() {
        for ok in ["w", "verilog-axis", "a.b", "opentitan-prims"] {
            assert!(root_is_plain(ok), "{ok:?} should pass");
        }
        for bad in [
            "", ".", "..", "a/b", "/abs", "a/", "a b", " a", "a\\b", "a\tb",
        ] {
            assert!(!root_is_plain(bad), "{bad:?} should be refused");
        }
    }

    /// `clear_stale` leaves a present clone alone, removes one whose checkout never ran
    /// (only `.git`) and an empty folder without asking git, refuses one whose status cannot
    /// be read, and refuses a row whose root is not one plain component.
    #[test]
    fn only_a_stale_clone_without_work_in_it_is_cleared() {
        let t = TempRoot::new("clear");
        good(&t);
        assert_eq!(clear_stale(&t.0, &row(), PIN), Ok(false));
        assert!(t.0.join("bench/w/src/rtl/a.v").is_file());

        // Only `.git`, naming a branch it never created: removed.
        let t = TempRoot::new("clear-unfinished");
        t.write("bench/w/src/.git/HEAD", "ref: refs/heads/main\n");
        assert!(matches!(
            clone_state(&t.0, &row(), PIN),
            CloneState::Stale(_)
        ));
        assert_eq!(clear_stale(&t.0, &row(), PIN), Ok(true));
        assert_eq!(clone_state(&t.0, &row(), PIN), CloneState::Missing);

        // A `git clone` killed before it wrote `HEAD`: no object, no commit, removed. With an
        // object in it git is asked, has no answer, and it stays.
        for d in ["objects/info", "objects/pack", "refs"] {
            std::fs::create_dir_all(t.0.join("bench/w/src/.git").join(d)).expect("dirs");
        }
        assert_eq!(clear_stale(&t.0, &row(), PIN), Ok(true));
        t.write("bench/w/src/.git/objects/pack/p.pack", "");
        let e = clear_stale(&t.0, &row(), PIN).expect_err("must refuse");
        assert!(
            e.contains("git rev-list") && e.contains("nothing removed"),
            "{e}"
        );
        assert!(t.0.join("bench/w/src/.git/objects/pack/p.pack").is_file());
        // A store behind a link is not an empty one: its disk may be away.
        #[cfg(unix)]
        {
            let objects = t.0.join("bench/w/src/.git/objects");
            std::fs::remove_dir_all(&objects).expect("rm");
            std::fs::create_dir(t.0.join("store")).expect("dir");
            std::os::unix::fs::symlink(t.0.join("store"), &objects).expect("link");
            clear_stale(&t.0, &row(), PIN).expect_err("must refuse");
            assert!(objects.is_symlink());
        }

        // A folder with nothing in it, and one that Finder has looked at: removed.
        let t = TempRoot::new("clear-empty");
        let src = t.0.join("bench/w/src");
        std::fs::create_dir_all(&src).expect("dirs");
        assert_eq!(clear_stale(&t.0, &row(), PIN), Ok(true));
        t.write("bench/w/src/.DS_Store", "");
        assert_eq!(clear_stale(&t.0, &row(), PIN), Ok(true));
        assert!(!src.exists());

        // Files and no `.git` at all: nobody can tell whose they are, nothing goes.
        t.write("bench/w/src/notes.txt", "mine\n");
        let e = clear_stale(&t.0, &row(), PIN).expect_err("must refuse");
        assert!(e.contains("nothing removed"), "{e}");
        assert!(src.join("notes.txt").is_file());

        // Files beside a `.git` git cannot read: the status check fails, nothing goes.
        let t = TempRoot::new("clear-unreadable");
        good(&t);
        t.write(
            "bench/w/src/.git/HEAD",
            "ffffffffffffffffffffffffffffffffffffffff\n",
        );
        let e = clear_stale(&t.0, &row(), PIN).expect_err("must refuse");
        assert!(e.contains("nothing removed"), "{e}");
        assert!(t.0.join("bench/w/src/rtl/a.v").is_file());

        // A root that is not one plain component is refused before anything is read.
        let mut w = row();
        w.root = "../w";
        let e = clear_stale(&t.0, &w, PIN).expect_err("must refuse");
        assert!(e.contains("not one plain path component"), "{e}");
        assert!(t.0.join("bench/w/src/rtl/a.v").is_file());
    }

    /// The same checks against a real repository made by git: a branch `HEAD` at the pin
    /// through a loose ref and, after `git pack-refs`, through `packed-refs`; then, under
    /// another pin, a stale clone with an untracked file or an unpushed commit is refused
    /// and the same clone without them is removed. Skips where git cannot run (the RHEL test job has none).
    #[test]
    fn a_real_clone_on_a_branch_and_its_local_changes() {
        let t = TempRoot::new("real");
        t.write("bench/w/src/rtl/a.v", "module a; endmodule\n");
        t.write("bench/w/src/sim/b.v", "module b; endmodule\n");
        let dest = t.0.join("bench/w/src");
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .arg("-C")
                .arg(&dest)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@example.invalid",
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(args)
                .output()
        };
        match git(&["init", "-q", "-b", "main"]) {
            Ok(o) if o.status.success() => {}
            _ => {
                eprintln!("SKIP a_real_clone_on_a_branch_and_its_local_changes: git unavailable");
                return;
            }
        }
        for args in [&["add", "-A"][..], &["commit", "-q", "-m", "x"][..]] {
            let o = git(args).expect("git");
            assert!(o.status.success(), "git {args:?}: {o:?}");
        }
        let o = git(&["rev-parse", "HEAD"]).expect("git");
        let real = String::from_utf8(o.stdout)
            .expect("utf-8")
            .trim()
            .to_string();
        let head = std::fs::read_to_string(dest.join(".git/HEAD")).expect("HEAD");
        assert!(head.starts_with("ref: "), "{head}");
        assert_eq!(clone_state(&t.0, &row(), &real), CloneState::Present);
        let o = git(&["pack-refs", "--all"]).expect("git");
        assert!(o.status.success());
        assert!(!dest.join(".git/refs/heads/main").exists());
        assert_eq!(clone_state(&t.0, &row(), &real), CloneState::Present);

        // Under another pin the clone is stale; an untracked file is local work.
        t.write("bench/w/src/notes.txt", "mine\n");
        let e = clear_stale(&t.0, &row(), PIN).expect_err("must refuse");
        assert!(
            e.contains("local changes") && e.contains("notes.txt"),
            "{e}"
        );
        assert!(dest.join("notes.txt").is_file());
        std::fs::remove_file(dest.join("notes.txt")).expect("rm");
        // Its commit is on no remote; once a remote branch has it, the clone goes.
        let e = clear_stale(&t.0, &row(), PIN).expect_err("must refuse");
        assert!(e.contains("on no remote branch"), "{e}");
        let o = git(&["update-ref", "refs/remotes/origin/main", "HEAD"]).expect("git");
        assert!(o.status.success());
        assert_eq!(clear_stale(&t.0, &row(), PIN), Ok(true));
        assert!(!dest.exists());
    }

    /// Real repositories under a [`TempRoot`]: `bench/w/up` is the upstream with one commit
    /// that holds every listed file, `bench/w/src` a clone of it made as `fetch --run` does.
    struct Repos {
        t: TempRoot,
        pin: String,
    }
    impl Repos {
        /// `None` where git cannot run (the RHEL test job has none).
        fn new(tag: &str) -> Option<Self> {
            let t = TempRoot::new(tag);
            t.write("bench/w/up/rtl/a.v", "module a; endmodule\n");
            t.write("bench/w/up/sim/b.v", "module b; endmodule\n");
            let mut r = Repos {
                t,
                pin: String::new(),
            };
            if r.try_git("up", &["init", "-q", "-b", "main"]).is_none() {
                eprintln!("SKIP {tag}: git unavailable");
                return None;
            }
            r.git("up", &["add", "-A"]);
            r.git("up", &["commit", "-q", "-m", "x"]);
            r.pin = r.git("up", &["rev-parse", "HEAD"]);
            r.git("", &["clone", "-q", "--no-checkout", "up", "src"]);
            r.git("src", &["fetch", "-q", "--depth", "1", "origin", &r.pin]);
            r.git("src", &["checkout", "-q", "--detach", &r.pin]);
            assert_eq!(r.state(&r.pin), CloneState::Present, "{tag}");
            Some(r)
        }
        fn try_git(&self, dir: &str, args: &[&str]) -> Option<String> {
            let o = std::process::Command::new("git")
                .arg("-C")
                .arg(self.t.0.join("bench/w").join(dir))
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args([
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "protocol.file.allow=always",
                ])
                .args(["-c", "core.hooksPath=/dev/null"])
                .args(args)
                .output()
                .ok()?;
            o.status
                .success()
                .then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
        }
        fn git(&self, dir: &str, args: &[&str]) -> String {
            self.try_git(dir, args)
                .unwrap_or_else(|| panic!("git {args:?} in {dir:?}"))
        }
        fn state(&self, sha: &str) -> CloneState {
            clone_state(&self.t.0, &row(), sha)
        }
        /// `clear_stale` under a pin the clone is not at.
        fn clear(&self) -> Result<bool, String> {
            clear_stale(&self.t.0, &row(), PIN)
        }
        /// The clone was refused for `why`, and it is whole and in its place.
        fn refused(&self, why: &str) {
            let e = self.clear().expect_err(why);
            assert!(e.contains(why) && e.contains("nothing removed"), "{e}");
            assert!(self.t.0.join("bench/w/src/rtl/a.v").is_file(), "{why}");
            self.nothing_aside();
        }
        fn nothing_aside(&self) {
            for e in std::fs::read_dir(self.t.0.join("bench/w")).expect("dir") {
                let n = e.expect("entry").file_name();
                assert!(!n.to_string_lossy().contains("removing"), "{n:?}");
            }
        }
    }

    /// Checkouts at the pin whose `HEAD` the files alone do not resolve are present: a
    /// branch that is itself a `ref:`, a worktree, and (where this git knows the format,
    /// 2.45 on) a reftable clone.
    #[test]
    fn a_head_only_git_can_resolve_is_present() {
        let Some(r) = Repos::new("chain") else { return };
        r.git(
            "src",
            &["symbolic-ref", "refs/heads/alias", "refs/heads/main"],
        );
        r.git("src", &["symbolic-ref", "HEAD", "refs/heads/alias"]);
        assert!(read_head(&r.t.0.join("bench/w/src/.git")).is_err());
        assert_eq!(r.state(&r.pin), CloneState::Present);
        assert_eq!(clear_stale(&r.t.0, &row(), &r.pin), Ok(false));

        let r = Repos::new("worktree").expect("git ran above");
        std::fs::remove_dir_all(r.t.0.join("bench/w/src")).expect("rm");
        r.git("up", &["worktree", "add", "-q", "--detach", "../src"]);
        assert!(r.t.0.join("bench/w/src/.git").is_file());
        assert_eq!(r.state(&r.pin), CloneState::Present);

        let r = Repos::new("reftable").expect("git ran above");
        std::fs::remove_dir_all(r.t.0.join("bench/w/src")).expect("rm");
        let clone = ["clone", "-q", "--ref-format=reftable", "up", "src"];
        if r.try_git("", &clone).is_none() {
            eprintln!("SKIP reftable: this git does not know the format");
            return;
        }
        assert!(read_head(&r.t.0.join("bench/w/src/.git")).is_err());
        assert_eq!(r.state(&r.pin), CloneState::Present);
        assert_eq!(r.clear(), Ok(true));
    }

    /// A stale clone with a clean tree is refused when a commit of it exists nowhere else:
    /// on a detached `HEAD`, on a branch that is not checked out, in the stash, and in a
    /// clone that holds only `.git`.
    #[test]
    fn a_stale_clone_with_a_commit_of_its_own_is_left() {
        let why = "a commit that is on no remote branch";
        let commit = ["commit", "-q", "--allow-empty", "-m", "mine"];
        let Some(r) = Repos::new("own-detached") else {
            return;
        };
        r.git("src", &commit);
        r.refused(why);

        let r = Repos::new("own-branch").expect("git ran above");
        r.git("src", &["checkout", "-q", "-b", "mine"]);
        r.git("src", &commit);
        r.git("src", &["checkout", "-q", "--detach", &r.pin]);
        r.refused(why);
        // Pushed, it is upstream's too, and the clone goes.
        r.git("src", &["push", "-q", "origin", "mine"]);
        assert_eq!(r.clear(), Ok(true));
        assert_eq!(r.state(PIN), CloneState::Missing);
        r.nothing_aside();

        let r = Repos::new("own-stash").expect("git ran above");
        r.t.write("bench/w/src/rtl/a.v", "module mine; endmodule\n");
        r.git("src", &["stash", "-q"]);
        r.refused(why);

        let r = Repos::new("own-only-git").expect("git ran above");
        r.git("src", &commit);
        for d in ["rtl", "sim"] {
            std::fs::remove_dir_all(r.t.0.join("bench/w/src").join(d)).expect("rm");
        }
        let e = r.clear().expect_err("must refuse");
        assert!(e.contains(why), "{e}");
        assert!(r.t.0.join("bench/w/src/.git").is_dir());

        // A disk that ignores case opens `.GIT` for `.git`; on any other git finds nothing.
        let r = Repos::new("own-case").expect("git ran above");
        r.git("src", &commit);
        let src = r.t.0.join("bench/w/src");
        std::fs::rename(src.join(".git"), src.join(".GIT")).expect("mv");
        r.clear().expect_err("must refuse");
        assert!(src.join(".GIT").is_dir());
    }

    /// What `fetch --run` left at an earlier pin goes, also when that pin is on no remote
    /// branch (a commit only a tag or a rewritten branch reached).
    #[test]
    fn a_clone_at_an_earlier_pin_on_no_branch_is_removed() {
        let Some(r) = Repos::new("off-branch") else {
            return;
        };
        r.git("up", &["checkout", "-q", "--detach"]);
        r.git("up", &["commit", "-q", "--allow-empty", "-m", "release"]);
        r.git("up", &["tag", "v1"]);
        let v1 = r.git("up", &["rev-parse", "HEAD"]);
        // Upstream's tags of other commits on no branch come with a clone too.
        r.git("up", &["commit", "-q", "--allow-empty", "-m", "next"]);
        r.git("up", &["tag", "v2"]);
        r.git("src", &["fetch", "-q", "--tags", "origin"]);
        r.git("src", &["fetch", "-q", "--depth", "1", "origin", "v1"]);
        r.git("src", &["checkout", "-q", "--detach", &v1]);
        assert_eq!(r.state(&v1), CloneState::Present);
        assert_eq!(r.clear(), Ok(true));
        assert_eq!(r.state(PIN), CloneState::Missing);
    }

    /// Finder's `.DS_Store`, at the top and below, does not keep a stale clone; any other
    /// untracked file does, also where the user's git config or global ignore file hides it,
    /// and so does a tracked `.DS_Store` with a change in it.
    #[test]
    fn a_finder_file_is_no_local_change() {
        assert!(is_finder_file("?? new/.DS_Store") && !is_finder_file(" M .DS_Store"));
        let Some(r) = Repos::new("finder") else {
            return;
        };
        r.t.write("bench/w/src/.DS_Store", "");
        r.t.write("bench/w/src/new/.DS_Store", "");
        r.t.write("bench/w/src/new/my.DS_Store", "");
        r.git("src", &["config", "status.showUntrackedFiles", "no"]);
        r.t.write("ignore", "my.DS_Store\n");
        let ignore = r.t.0.join("ignore");
        let ignore = ignore.to_str().expect("utf-8");
        r.git("src", &["config", "core.excludesFile", ignore]);
        r.refused("local changes (?? new/my.DS_Store)");
        std::fs::remove_file(r.t.0.join("bench/w/src/new/my.DS_Store")).expect("rm");
        assert_eq!(r.clear(), Ok(true));

        // A clone whose checkout never ran, looked at in Finder.
        r.git("", &["clone", "-q", "--no-checkout", "up", "src"]);
        r.t.write("bench/w/src/.DS_Store", "");
        assert_eq!(r.clear(), Ok(true));
    }

    /// What another process does between the check and the removal is seen: the clone is
    /// put back, as local work or as the pinned checkout it became.
    #[test]
    fn a_clone_that_changes_before_the_removal_is_put_back() {
        let Some(r) = Repos::new("race") else { return };
        let notes = r.t.0.join("bench/w/src/notes.txt");
        let e = clear_stale_with(&r.t.0, &row(), PIN, || {
            std::fs::write(&notes, "mine\n").expect("write");
        })
        .expect_err("must refuse");
        assert!(e.contains("notes.txt"), "{e}");
        assert!(notes.is_file());
        r.nothing_aside();
        std::fs::remove_file(&notes).expect("rm");

        let b = r.t.0.join("bench/w/src/sim/b.v");
        let text = std::fs::read_to_string(&b).expect("read");
        r.git("src", &["update-index", "--assume-unchanged", "sim/b.v"]);
        std::fs::remove_file(&b).expect("rm");
        let cleared = clear_stale_with(&r.t.0, &row(), &r.pin, || {
            std::fs::write(&b, &text).expect("write");
        });
        assert_eq!(cleared, Ok(false));
        assert_eq!(r.state(&r.pin), CloneState::Present);
        r.nothing_aside();

        // A folder that already has the removal's name is not written over.
        let aside = format!("bench/w/src.removing-{}", std::process::id());
        std::fs::create_dir(r.t.0.join(&aside)).expect("dir");
        let e = r.clear().expect_err("must refuse");
        assert!(e.contains("is in the way"), "{e}");
        assert!(b.is_file() && r.t.0.join(&aside).is_dir());
    }

    /// A run cut between the rename and the removal leaves a whole repository under
    /// `bench/`, which this repository's `.gitignore` must keep out of `git status`.
    #[test]
    fn a_clone_left_under_the_removal_name_is_gitignored() {
        let Some(r) = Repos::new("left") else { return };
        let root = crate::resolve_bench_root().expect("repository root");
        let ignore = std::fs::read_to_string(root.join(".gitignore")).expect(".gitignore");
        r.t.write(".gitignore", &ignore);
        let home = r.t.0.join("bench/w");
        std::fs::rename(home.join("up"), home.join("src.removing-1")).expect("mv");
        r.git("../..", &["init", "-q"]);
        let seen = r.git("../..", &["status", "--porcelain", "--untracked-files=all"]);
        assert_eq!(seen, "?? .gitignore");
    }
}
