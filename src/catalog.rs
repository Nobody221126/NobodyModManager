pub mod manage;
use super::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const MANAGER: &str = "com.nobodymodmanager";

pub(super) struct Entry {
    pub metadata: packages::Metadata,
    pub path: PathBuf,
}
impl Entry {
    pub fn label(&self) -> String {
        format!(
            "{} {}",
            display_name(&self.metadata.guid, &self.metadata.name),
            self.metadata.version
        )
    }

    pub fn status(&self) -> ModStatus {
        ModStatus {
            id: self.metadata.guid.clone(),
            name: super::display_name(&self.metadata.guid, &self.metadata.name),
            plugin_name: Some(self.metadata.name.clone()),
            version: self.metadata.version.clone(),
            available: true,
        }
    }
}
fn key(id: &str) -> String {
    format!("{:x}", Sha256::digest(id.to_ascii_lowercase().as_bytes()))
}
fn valid_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || id.len() > 512
        || id.chars().any(char::is_control)
        || id.eq_ignore_ascii_case(MANAGER)
    {
        return Err(format!("Invalid or reserved plugin GUID: {id}"));
    }
    Ok(())
}
fn valid_leaf(leaf: &str) -> bool {
    !leaf.is_empty()
        && leaf != "."
        && leaf != ".."
        && !leaf.contains(['/', '\\', ':'])
        && !leaf.ends_with(['.', ' '])
        && !leaf.chars().any(char::is_control)
        && leaf.to_ascii_lowercase().ends_with(".dll")
        && !leaf.eq_ignore_ascii_case("NobodyModManager.dll")
}
pub(super) fn entries(home: &Path) -> Result<Vec<Entry>, String> {
    let dir = home.join("catalog");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    no_link(&dir)?;
    let mut result = Vec::new();
    for d in fs::read_dir(&dir).map_err(|e| err("Cannot read catalog", e))? {
        let d = d.map_err(|e| err("Cannot inspect catalog entry", e))?;
        let path = d.path();
        no_link(&path)?;
        if !path.is_dir() {
            return Err(format!("Unexpected catalog entry: {}", path.display()));
        }
        let mut files = fs::read_dir(&path).map_err(|e| err("Cannot read package directory", e))?;
        let file = files
            .next()
            .ok_or("Empty catalog entry")?
            .map_err(|e| err("Cannot inspect package", e))?
            .path();
        if files.next().is_some() {
            return Err(format!("Unexpected files in catalog: {}", path.display()));
        }
        required_file(&file)?;
        let name = file
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Invalid catalog filename")?;
        if !valid_leaf(name) {
            return Err(format!("Invalid catalog filename: {name}"));
        }
        let metadata = packages::read_plugin(&file)?;
        valid_id(&metadata.guid)?;
        if d.file_name().to_string_lossy() != key(&metadata.guid) {
            return Err("Catalog GUID does not match directory".into());
        }
        result.push(Entry {
            metadata,
            path: file,
        });
    }
    result.sort_by(|a, b| a.metadata.guid.cmp(&b.metadata.guid));
    Ok(result)
}
pub(super) fn import(home: &Path, source: &Path) -> Result<ModStatus, String> {
    required_file(source)?;
    let (metadata, bytes, leaf) = packages::read_package(source)?;
    valid_id(&metadata.guid)?;
    if !valid_leaf(&leaf) {
        return Err("Invalid or reserved plugin filename".into());
    }
    for p in &PACKAGES {
        if p.id.eq_ignore_ascii_case(&metadata.guid) {
            let legacy = home.join("mods").join(p.file);
            if legacy.exists() {
                no_link(&home.join("mods"))?;
                required_file(&legacy)?;
                return if fs::read(&legacy).map_err(|e| err("Cannot read legacy mod", e))? == bytes
                {
                    Ok(ModStatus {
                        id: p.id.into(),
                        name: super::display_name(&metadata.guid, &metadata.name),
                        plugin_name: Some(metadata.name),
                        version: metadata.version,
                        available: true,
                    })
                } else {
                    Err(format!(
                        "Different content already exists for GUID {}",
                        metadata.guid
                    ))
                };
            }
        }
    }
    for existing in entries(home)? {
        if existing.metadata.guid.eq_ignore_ascii_case(&metadata.guid) {
            return if fs::read(&existing.path).map_err(|e| err("Cannot read catalog mod", e))?
                == bytes
            {
                Ok(existing.status())
            } else {
                Err(format!(
                    "Different content already exists for GUID {}",
                    metadata.guid
                ))
            };
        }
    }
    fs::create_dir_all(home).map_err(|e| err("Cannot create launcher directory", e))?;
    no_link(home)?;
    let dir = home.join("catalog");
    if !dir.exists() {
        fs::create_dir(&dir).map_err(|e| err("Cannot create catalog", e))?;
    }
    no_link(&dir)?;
    // A crash during import must not pollute catalog discovery.
    let temp = home.join(format!(".nmm-import-{}", unique()));
    fs::create_dir(&temp).map_err(|e| err("Cannot create catalog staging", e))?;
    let result = (|| {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(temp.join(&leaf))
            .map_err(|e| err("Cannot create catalog package", e))?;
        f.write_all(&bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| err("Cannot write catalog package", e))?;
        drop(f);
        fs::rename(&temp, dir.join(key(&metadata.guid)))
            .map_err(|e| err("Cannot commit catalog package", e))?;
        Ok(ModStatus {
            id: metadata.guid.clone(),
            name: super::display_name(&metadata.guid, &metadata.name),
            plugin_name: Some(metadata.name),
            version: metadata.version,
            available: true,
        })
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp.join(&leaf));
        let _ = fs::remove_dir(&temp);
    }
    result
}

pub(super) fn satisfies(version: &str, requirement: &str) -> Result<bool, String> {
    let raw = requirement.trim();
    let (op, value) = if let Some(x) = raw.strip_prefix(">=") {
        (">=", x.trim())
    } else if let Some(x) = raw.strip_prefix('=') {
        ("=", x.trim())
    } else {
        ("=", raw)
    };
    let target = semver::Version::parse(value).map_err(|_| format!("Unsupported dependency constraint '{requirement}'; supported forms: 1.2.3, =1.2.3, >=1.2.3"))?;
    let actual =
        plugin_version(version).ok_or_else(|| format!("Invalid installed version '{version}'"))?;
    let ordering = actual.cmp_precedence(&target);
    Ok(if op == ">=" {
        !ordering.is_lt()
    } else {
        ordering.is_eq()
    })
}

fn plugin_version(value: &str) -> Option<semver::Version> {
    if let Ok(version) = semver::Version::parse(value) {
        return Some(version);
    }
    // BepInEx maps System.Version to major.minor.build, ignoring the revision.
    let parts: Vec<u64> = value
        .split('.')
        .map(|part| part.parse::<i32>().ok().and_then(|n| u64::try_from(n).ok()))
        .collect::<Option<_>>()?;
    match parts.as_slice() {
        [major, minor] => Some(semver::Version::new(*major, *minor, 0)),
        [major, minor, patch] | [major, minor, patch, _] => {
            Some(semver::Version::new(*major, *minor, *patch))
        }
        _ => None,
    }
}

pub(super) fn resolve(home: &Path, enabled: &BTreeSet<String>) -> Result<Vec<PathBuf>, String> {
    let all = inventory(home)?;
    let report = super::compatibility::evaluate(&all, enabled);
    if !report.issues.is_empty() {
        return Err(report
            .issues
            .iter()
            .map(|i| i.message.as_str())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    Ok(enabled
        .iter()
        .filter_map(|id| all.get(id).map(|e| e.path.clone()))
        .collect())
}
pub(super) fn inventory(home: &Path) -> Result<BTreeMap<String, Entry>, String> {
    let mut all = BTreeMap::new();
    for entry in entries(home)? {
        let id = entry.metadata.guid.clone();
        if all.insert(id.clone(), entry).is_some() {
            return Err(format!("Duplicate mod GUID: {id}"));
        }
    }
    for p in &PACKAGES {
        match read_legacy(home, p) {
            Ok(Some(entry)) => {
                if all.keys().any(|id| id.eq_ignore_ascii_case(p.id)) {
                    return Err(format!("Duplicate mod GUID: {}", p.id));
                }
                all.insert(entry.metadata.guid.clone(), entry);
            }
            Ok(None) => {}
            Err(e) if all.keys().any(|id| id.eq_ignore_ascii_case(p.id)) => return Err(e),
            Err(_) => {}
        }
    }
    Ok(all)
}

pub(super) fn statuses(home: &Path, all: &BTreeMap<String, Entry>) -> Vec<ModStatus> {
    let mut mods: Vec<_> = PACKAGES
        .iter()
        .map(|package| {
            all.values()
                .find(|entry| entry.metadata.guid.eq_ignore_ascii_case(package.id))
                .map(Entry::status)
                .unwrap_or_else(|| ModStatus {
                    id: package.id.into(),
                    name: package.name.into(),
                    plugin_name: None,
                    version: "Unknown".into(),
                    available: home.join("mods").join(package.file).is_file(),
                })
        })
        .collect();
    mods.extend(
        all.values()
            .filter(|entry| {
                !PACKAGES
                    .iter()
                    .any(|p| p.id.eq_ignore_ascii_case(&entry.metadata.guid))
            })
            .map(Entry::status),
    );
    mods
}
pub(super) fn read_legacy(home: &Path, package: &Package) -> Result<Option<Entry>, String> {
    let dir = home.join("mods");
    let path = dir.join(package.file);
    match fs::symlink_metadata(&path) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(err("Cannot inspect legacy mod", e)),
    }
    no_link(&dir)?;
    required_file(&path)?;
    let metadata = packages::read_plugin(&path)
        .map_err(|e| format!("Unsupported legacy mod {}: {e}", path.display()))?;
    if metadata.guid != package.id {
        return Err(format!("Legacy mod GUID mismatch: {}", path.display()));
    }
    Ok(Some(Entry { metadata, path }))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn entry(guid: &str, version: &str, dependencies: Vec<packages::Dependency>) -> Entry {
        Entry {
            metadata: packages::Metadata {
                guid: guid.into(),
                name: guid.into(),
                version: version.into(),
                dependencies,
                incompatibilities: vec![],
            },
            path: PathBuf::new(),
        }
    }
    #[test]
    fn version_constraints_are_exact_or_minimum() {
        assert!(satisfies("1.2.3", "1.2.3").unwrap());
        assert!(!satisfies("1.3.0", "1.2.3").unwrap());
        assert!(satisfies("1.3.0", ">=1.2.3").unwrap());
        assert!(!satisfies("1.1.0", ">=1.2.3").unwrap());
        assert!(satisfies("1.3.0", "^1.2.3").is_err());
        assert!(satisfies("1.2.3+build.2", "1.2.3+build.1").unwrap());
        assert!(satisfies("1.2.3+build.1", ">=1.2.3+build.2").unwrap());
        assert!(satisfies("1.2.3.4", "1.2.3").unwrap());
    }
    #[test]
    fn required_dependencies_must_be_selected_present_and_compatible() {
        let dep = || packages::Dependency {
            guid: "dep".into(),
            hard: true,
            version_req: Some("1.2.3".into()),
        };
        let mut all = BTreeMap::new();
        all.insert("app".into(), entry("app", "1.0.0", vec![dep()]));
        all.insert("dep".into(), entry("dep", "1.3.0", vec![]));
        let mut enabled = BTreeSet::from(["app".to_string()]);
        let evaluate = super::super::compatibility::evaluate;
        assert!(evaluate(&all, &enabled).issues[0]
            .message
            .contains("disabled"));
        enabled.insert("dep".into());
        let report = evaluate(&all, &enabled);
        assert!(report.issues[0].message.contains("Installed: 1.3.0"));
        assert!(report.load_order.is_empty());
        all.remove("dep");
        assert!(evaluate(&all, &enabled).issues[0]
            .message
            .contains("missing"));
        all.insert("dep".into(), entry("dep", "1.2.3+build", vec![]));
        assert!(evaluate(&all, &enabled).issues.is_empty());
        all.get_mut("app").unwrap().metadata.dependencies[0].version_req = Some("^1.2.3".into());
        assert!(evaluate(&all, &enabled).issues[0]
            .message
            .contains("Unsupported"));
    }

    #[test]
    fn identifies_only_actual_cycle_members_and_orders_valid_optional_dependencies() {
        use super::super::compatibility::evaluate;
        let dep = |guid: &str, hard| packages::Dependency {
            guid: guid.into(),
            hard,
            version_req: None,
        };
        let all = BTreeMap::from([
            ("a".into(), entry("a", "1.0.0", vec![dep("b", false)])),
            ("b".into(), entry("b", "1.0.0", vec![dep("a", true)])),
            ("c".into(), entry("c", "1.0.0", vec![dep("b", true)])),
            (
                "d".into(),
                entry("d", "1.0.0", vec![dep("e", false), dep("missing", false)]),
            ),
            ("e".into(), entry("e", "1.0.0", vec![])),
        ]);
        let enabled = all.keys().cloned().collect();
        let report = evaluate(&all, &enabled);
        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].mod_ids, ["a", "b"]);
        assert_eq!(report.load_order.len(), 1);
        assert_eq!(report.load_order[0].before_id, "e");
        assert_eq!(report.load_order[0].after_id, "d");
    }
    #[test]
    fn interrupted_import_is_outside_discovery() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir(t.path().join(".nmm-import-crashed")).unwrap();
        fs::write(t.path().join(".nmm-import-crashed/partial.dll"), b"partial").unwrap();
        assert!(entries(t.path()).unwrap().is_empty());
        assert!(t.path().join(".nmm-import-crashed/partial.dll").exists());
    }
}
