//! The version that `ispan rules use` records (BR-14, BR-20). Holds profile names and
//! versions only, never anything of an invoice.
use crate::{engine::cache_dir, *};
use std::{
    collections::BTreeMap,
    fs,
    io::{Error, ErrorKind, Read},
    path::Path,
};

const FILE: &str = "ispan-selection.toml";
const LOCK: &str = "ispan-selection.lock";
const MAX: u64 = 64 * 1024;

fn broken(text: &str) -> Problem {
    Problem::new("RULES_SELECTION", text)
}

/// No file, or no folder to hold one, means no choice. Anything else that cannot be read
/// stops the run: silently using another version would be worse.
pub(crate) fn read(dir: Option<&Path>) -> Result<BTreeMap<String, String>, Problem> {
    let Ok(folder) = cache_dir(dir) else {
        return Ok(BTreeMap::new());
    };
    let path = folder.join(FILE);
    match load(&path) {
        Ok(Some(selected)) => Ok(selected),
        // A link that leads nowhere is a file somebody expects to be there.
        Ok(None) if fs::symlink_metadata(&path).is_err() => Ok(BTreeMap::new()),
        _ => Err(broken(
            "cannot read ispan-selection.toml, the file of \"ispan rules use\"",
        )),
    }
}
/// `None`: there is no file.
fn load(path: &Path) -> Result<Option<BTreeMap<String, String>>, ()> {
    let absent = |e: &Error| matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
    match fs::metadata(path) {
        Ok(data) if data.is_file() => {}
        Err(e) if absent(&e) => return Ok(None),
        _ => return Err(()),
    }
    let mut text = String::new();
    fs::File::open(path)
        .and_then(|file| file.take(MAX + 1).read_to_string(&mut text))
        .map_err(|_| ())?;
    // Half a file could hide a choice.
    if text.len() as u64 > MAX {
        return Err(());
    }
    let selected = invoicespan_rules::selection(&text).map_err(|_| ())?;
    let known = catalogue().map_err(|_| ())?.profile;
    // Every choice, not only the one this run needs: `write` copies all of them, so a value
    // that is let in here would be in the next file too.
    let listed = |id: &str, v: &str| known.iter().any(|p| p.id == id && p.version == v);
    let all = selected.iter().all(|(id, version)| listed(id, version));
    all.then_some(Some(selected)).ok_or(())
}

/// One `ispan rules use` at a time, from reading the old choices to writing the new ones.
/// The system releases the lock when the file is closed, also after a crash.
#[allow(clippy::disallowed_methods)]
fn lock(folder: &Path) -> std::io::Result<fs::File> {
    let path = folder.join(LOCK);
    if fs::symlink_metadata(&path).is_ok_and(|data| !data.is_file()) {
        return Err(ErrorKind::AlreadyExists.into());
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    file.lock()?;
    Ok(file)
}

/// With [`lock`], the only place where ispan itself writes to disk. A new file, then a
/// rename: readers see the old choice or the new one, never half of one.
#[allow(clippy::disallowed_methods)]
fn write(folder: &Path, selected: &BTreeMap<String, String>) -> std::io::Result<()> {
    use std::io::Write;
    let mut text = String::from("# Written by \"ispan rules use\".\nschema = 1\n\n[selected]\n");
    for (id, version) in selected {
        text.push_str(&format!("{id} = \"{version}\"\n"));
    }
    // `create_new` never opens what is already there, a link included. Whatever is there is
    // not ours, so it stays and the next name is tried.
    let mut names = (0..100).map(|n| folder.join(format!("{FILE}.{}-{n}.tmp", std::process::id())));
    let (draft, mut file) = loop {
        let draft = names.next().ok_or(ErrorKind::AlreadyExists)?;
        match fs::File::create_new(&draft) {
            Ok(file) => break (draft, file),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    };
    let result = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&draft, folder.join(FILE)));
    if result.is_err() {
        let _ = fs::remove_file(&draft);
    }
    result
}

/// What `ispan rules use` did.
#[derive(Debug)]
pub struct Used {
    pub profile: Profile,
    /// A damaged file was replaced; choices for other profiles are gone.
    pub repaired: bool,
}

/// Records `ID@VERSION`, or removes the choice for `ID`.
pub fn use_rules(spec: &str, today: &str, dir: Option<&Path>) -> Result<Used, RunError> {
    let profile = load_profile(spec, &Choice::on(today))?;
    let refused = || broken("cannot write ispan-selection.toml in the rules cache");
    let folder = cache_dir(dir).map_err(|_| refused())?;
    // Nothing recorded and nothing to record: no folder is made for that.
    if profile.selected_by != "ARGUMENT" && !folder.exists() {
        return Ok(Used {
            profile,
            repaired: false,
        });
    }
    fs::create_dir_all(&folder).map_err(|_| refused())?;
    let _lock = lock(&folder).map_err(|_| refused())?;
    let before = read(dir);
    let repaired = before.is_err();
    let mut selected = before.unwrap_or_default();
    if profile.selected_by == "ARGUMENT" {
        selected.insert(profile.id.clone(), profile.version.clone());
    } else if selected.remove(&profile.id).is_none() && !repaired {
        return Ok(Used { profile, repaired });
    }
    write(&folder, &selected).map_err(|_| refused())?;
    Ok(Used { profile, repaired })
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-22";
    fn files(dir: &Path) -> Vec<String> {
        let names = fs::read_dir(dir).unwrap().map(|f| f.unwrap().file_name());
        let mut names: Vec<_> = names.map(|n| n.into_string().unwrap()).collect();
        names.sort();
        names
    }
    fn resolve(spec: &str, dir: &Path) -> Result<(String, &'static str), &'static str> {
        resolve_profile(spec, DAY, Some(dir))
            .map(|(p, _)| (p.version.clone(), p.selected_by))
            .map_err(|e| e.code)
    }

    #[test]
    fn a_choice_lasts_until_it_is_removed() {
        let temp = tempfile::tempdir().unwrap();
        // The folder does not exist yet: `use` works before the first fetch.
        let dir = temp.path().join("cache");
        assert_eq!(resolve("peppol", &dir), Ok(("3.0.22".into(), "DATE")));
        use_rules("peppol", DAY, Some(&dir)).unwrap();
        assert!(!dir.exists());
        use_rules("peppol@3.1.0", DAY, Some(&dir)).unwrap();
        use_rules("xrechnung@3.0.2", DAY, Some(&dir)).unwrap();
        assert_eq!(resolve("peppol", &dir), Ok(("3.1.0".into(), "RULES_USE")));
        assert_eq!(
            resolve("xrechnung", &dir),
            Ok(("3.0.2".into(), "RULES_USE"))
        );
        assert_eq!(
            resolve("peppol@3.0.22", &dir),
            Ok(("3.0.22".into(), "ARGUMENT"))
        );
        use_rules("peppol", DAY, Some(&dir)).unwrap();
        assert_eq!(resolve("peppol", &dir), Ok(("3.0.22".into(), "DATE")));
        assert_eq!(
            resolve("xrechnung", &dir),
            Ok(("3.0.2".into(), "RULES_USE"))
        );
        assert_eq!(files(&dir), [LOCK, FILE]);
        for (spec, code) in [
            ("", "BAD_ARGUMENT"),
            ("peppol@9.9", "BAD_ARGUMENT"),
            ("zugferd", "NOT_SUPPORTED"),
        ] {
            assert_eq!(use_rules(spec, DAY, Some(&dir)).unwrap_err().code, code);
        }
    }

    #[test]
    fn a_damaged_file_never_selects_another_version() {
        let temp = tempfile::tempdir().unwrap();
        let (dir, file) = (temp.path(), temp.path().join(FILE));
        for text in [
            "",
            "schema = 1",
            "schema = 2\n[selected]\n",
            "schema = 1\n[selected]\npeppol = 3\n",
            "schema = 1\n[selected]\npeppol = \"3.0.22",
            "schema = 1\nextra = 1\n[selected]\n",
            // Well-formed, but this ispan does not have the version.
            "schema = 1\n[selected]\npeppol = \"3.0.21\"\n",
            "schema = 1\n[selected]\npeppol = \"\"\n",
            // A choice that this ispan would not notice.
            "schema = 1\n[selected]\npepol = \"3.1.0\"\n",
        ] {
            fs::write(&file, text).unwrap();
            assert_eq!(resolve("peppol", dir), Err("RULES_SELECTION"), "{text}");
            // The version is written out, so the file is not read.
            assert_eq!(
                resolve("peppol@3.1.0", dir),
                Ok(("3.1.0".into(), "ARGUMENT"))
            );
            // A mistake in the argument is reported first.
            assert_eq!(resolve("other", dir), Err("BAD_ARGUMENT"));
        }
        // A bad choice for one profile stops the others too: the file is damaged.
        fs::write(&file, "schema = 1\n[selected]\npeppol = \"3.0.21\"\n").unwrap();
        assert_eq!(resolve("xrechnung", dir), Err("RULES_SELECTION"));
        fs::write(&file, [0xff, 0xfe]).unwrap();
        assert_eq!(resolve("peppol", dir), Err("RULES_SELECTION"));
        assert!(use_rules("peppol", DAY, Some(dir)).unwrap().repaired);
        assert_eq!(resolve("peppol", dir), Ok(("3.0.22".into(), "DATE")));
        fs::remove_file(&file).unwrap();
        fs::create_dir(&file).unwrap();
        assert_eq!(resolve("peppol", dir), Err("RULES_SELECTION"));
        let e = use_rules("peppol@3.1.0", DAY, Some(dir)).unwrap_err();
        assert_eq!((e.code, e.exit()), ("RULES_SELECTION", 5));
        assert_eq!(files(dir), [LOCK, FILE]);
    }

    #[test]
    fn whatever_was_in_the_file_a_choice_that_worked_can_be_read_again() {
        let temp = tempfile::tempdir().unwrap();
        let (dir, file) = (temp.path(), temp.path().join(FILE));
        for value in [
            "9.9".to_owned(),
            // The file is within the limit; written out again it would be longer.
            "x".repeat(MAX as usize - 47),
            // Valid TOML that needs escapes.
            r#"3.0.2\" #"#.to_owned(),
            r"3.0.2\n".to_owned(),
        ] {
            let text = format!("schema=1\n[selected]\nxrechnung=\"{value}\"\n");
            assert!(text.len() as u64 <= MAX);
            fs::write(&file, text).unwrap();
            assert_eq!(resolve("peppol", dir), Err("RULES_SELECTION"));
            assert!(use_rules("peppol@3.1.0", DAY, Some(dir)).unwrap().repaired);
            assert_eq!(resolve("peppol", dir), Ok(("3.1.0".into(), "RULES_USE")));
            assert_eq!(resolve("xrechnung", dir), Ok(("3.0.2".into(), "DATE")));
        }
    }

    #[test]
    fn the_whole_file_counts_and_nothing_longer_than_the_limit() {
        let temp = tempfile::tempdir().unwrap();
        let (dir, file) = (temp.path(), temp.path().join(FILE));
        let choice = "schema = 1\n[selected]\npeppol = \"3.1.0\"\n";
        for (length, expected) in [
            (MAX - 1, Ok(("3.1.0".into(), "RULES_USE"))),
            (MAX, Ok(("3.1.0".into(), "RULES_USE"))),
            (MAX + 1, Err("RULES_SELECTION")),
        ] {
            let padding = "#".repeat(length as usize - choice.len() - 1);
            fs::write(&file, format!("{padding}\n{choice}")).unwrap();
            assert_eq!(fs::metadata(&file).unwrap().len(), length);
            assert_eq!(resolve("peppol", dir), expected);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_nowhere_and_a_foreign_draft() {
        use std::os::unix::fs::symlink;
        let temp = tempfile::tempdir().unwrap();
        let (dir, other) = (temp.path().join("cache"), temp.path().join("other"));
        fs::create_dir(&dir).unwrap();
        symlink(&other, dir.join(FILE)).unwrap();
        assert_eq!(resolve("peppol", &dir), Err("RULES_SELECTION"));
        assert!(list_rules(Some(&dir), DAY).run_error.is_some());
        // Somebody else's file under the name of our draft is neither used nor removed.
        fs::write(&other, "keep").unwrap();
        let draft = dir.join(format!("{FILE}.{}-0.tmp", std::process::id()));
        symlink(&other, &draft).unwrap();
        assert!(use_rules("peppol@3.1.0", DAY, Some(&dir)).unwrap().repaired);
        assert_eq!(fs::read_to_string(&other).unwrap(), "keep");
        assert!(fs::symlink_metadata(&draft).unwrap().is_symlink());
        assert_eq!(resolve("peppol", &dir), Ok(("3.1.0".into(), "RULES_USE")));
        // A lock that is not a file of its own is refused.
        fs::remove_file(dir.join(LOCK)).unwrap();
        symlink(&other, dir.join(LOCK)).unwrap();
        let e = use_rules("peppol", DAY, Some(&dir)).unwrap_err();
        assert_eq!(e.code, "RULES_SELECTION");
    }

    #[test]
    fn two_choices_at_once_are_both_kept() {
        for _ in 0..50 {
            let temp = tempfile::tempdir().unwrap();
            let dir = temp.path().join("cache");
            std::thread::scope(|s| {
                for spec in ["peppol@3.1.0", "xrechnung@3.0.2", "en16931@1.3.16"] {
                    let dir = &dir;
                    s.spawn(move || use_rules(spec, DAY, Some(dir)).unwrap());
                }
            });
            let selected = read(Some(&dir)).unwrap();
            assert_eq!(selected.len(), 3, "{selected:?}");
        }
    }

    #[test]
    fn a_choice_that_is_not_supported_shows_in_the_list() {
        let temp = tempfile::tempdir().unwrap();
        let text = "schema = 1\n[selected]\npeppol = \"3.0.21\"\n";
        fs::write(temp.path().join(FILE), text).unwrap();
        let list = list_rules(Some(temp.path()), DAY);
        assert_eq!(list.run_error.unwrap().code, "RULES_SELECTION");
        assert!(!list.profiles.is_empty());
        assert!(list.profiles.iter().all(|p| !p.selected));
    }

    #[test]
    fn readers_never_see_half_a_file() {
        let temp = tempfile::tempdir().unwrap();
        let choice = |v: &str| BTreeMap::from([("peppol".to_owned(), v.to_owned())]);
        write(temp.path(), &choice("3.0.22")).unwrap();
        std::thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..50 {
                    for v in ["3.0.22", "3.1.0"] {
                        write(temp.path(), &choice(v)).unwrap();
                    }
                }
            });
            for _ in 0..500 {
                let seen = read(Some(temp.path())).unwrap();
                assert!(seen == choice("3.0.22") || seen == choice("3.1.0"));
            }
        });
    }
}
