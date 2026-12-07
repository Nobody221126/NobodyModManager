use dotscope::{
    metadata::{customattributes::CustomAttributeArgument as Arg, typesystem::CilTypeReference},
    CilObject,
};
use std::{
    collections::HashSet,
    fs::File,
    io::{Cursor, Read},
    path::Path,
};

const MAX_ARCHIVE: u64 = 32 * 1024 * 1024;
const MAX_DLL: u64 = 16 * 1024 * 1024;
const MAX_TOTAL: u64 = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Dependency {
    pub guid: String,
    pub version_req: Option<String>,
    pub hard: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Metadata {
    pub guid: String,
    pub name: String,
    pub version: String,
    pub dependencies: Vec<Dependency>,
    pub incompatibilities: Vec<String>,
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let f = File::open(path).map_err(|e| format!("Cannot open package: {e}"))?;
    if f.metadata().map_err(|e| e.to_string())?.len() > limit {
        return Err("File is too large".into());
    }
    let mut data = Vec::new();
    f.take(limit + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > limit {
        return Err("File is too large".into());
    }
    Ok(data)
}

// Windows treats these spellings as aliases or device paths, even on a non-Windows host.
fn valid_component(s: &str) -> bool {
    if s.is_empty()
        || s == "."
        || s == ".."
        || s.ends_with([' ', '.'])
        || s.chars().any(|c| c < ' ' || "<>:\"\\|?*".contains(c))
    {
        return false;
    }
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CLOCK$" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    if stem.len() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && matches!(stem.as_bytes()[3], b'1'..=b'9')
    {
        return false;
    }
    !matches!(
        stem.as_str(),
        "COM¹" | "COM²" | "COM³" | "LPT¹" | "LPT²" | "LPT³"
    )
}

fn dll_leaf(name: &str) -> Result<String, String> {
    if !valid_component(name) || !name.to_ascii_lowercase().ends_with(".dll") || name.len() <= 4 {
        return Err("Invalid DLL filename".into());
    }
    Ok(name.to_owned())
}

fn ctor_type(reference: &CilTypeReference) -> Option<String> {
    match reference {
        CilTypeReference::MemberRef(m) if m.name.as_ref() == ".ctor" => {
            m.declaredby.fullname().map(|s| s.to_string())
        }
        _ => None,
    }
}

fn string_arg(arg: &Arg) -> Result<String, String> {
    match arg {
        Arg::String(Some(s))
            if !s.trim().is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control) =>
        {
            Ok(s.clone())
        }
        _ => Err("Invalid attribute string".into()),
    }
}

fn valid_guid(guid: &str) -> bool {
    !guid.is_empty()
        && guid
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'-'))
}

fn parse_metadata(data: &[u8]) -> Result<Metadata, String> {
    // Never execute the assembly. A panic in a third-party parser becomes a rejected file.
    std::panic::catch_unwind(|| parse_metadata_inner(data))
        .map_err(|_| "Malformed .NET metadata".to_string())?
}

fn parse_metadata_inner(data: &[u8]) -> Result<Metadata, String> {
    let assembly =
        CilObject::from_mem(data.to_vec()).map_err(|e| format!("Invalid .NET assembly: {e}"))?;
    let types = assembly.types();
    let mut found = None;
    for entry in types.iter() {
        let ty = entry.value();
        let attrs: Vec<_> = ty
            .custom_attributes
            .iter()
            .map(|(_, a)| a.clone())
            .collect();
        let plugins: Vec<_> = attrs
            .iter()
            .filter(|a| ctor_type(&a.constructor).as_deref() == Some("BepInEx.BepInPlugin"))
            .collect();
        if plugins.is_empty() {
            continue;
        }
        if found.is_some() || plugins.len() != 1 {
            return Err("Multiple plugin classes in assembly".into());
        }
        let mut base = ty.base();
        let mut valid_base = false;
        for _ in 0..64 {
            let Some(b) = base else { break };
            if b.fullname() == "BepInEx.Unity.IL2CPP.BasePlugin" {
                valid_base = true;
                break;
            }
            base = b.base();
        }
        if !valid_base {
            return Err("Plugin does not visibly inherit IL2CPP BasePlugin".into());
        }
        let p = plugins[0];
        if p.fixed_args.len() != 3 || !p.named_args.is_empty() {
            return Err("Invalid BepInPlugin attribute".into());
        }
        let guid = string_arg(&p.fixed_args[0])?;
        if !valid_guid(&guid) {
            return Err("Invalid plugin GUID".into());
        }
        let name = string_arg(&p.fixed_args[1])?;
        let version = string_arg(&p.fixed_args[2])?;
        // BepInEx also accepts System.Version (two to four numeric components).
        if semver::Version::parse(&version).is_err() {
            let parts: Vec<_> = version.split('.').collect();
            if !(2..=4).contains(&parts.len())
                || parts
                    .iter()
                    .any(|x| x.is_empty() || x.parse::<i32>().map_or(true, |n| n < 0))
            {
                return Err("Invalid plugin version".into());
            }
        }
        let mut dependencies = Vec::new();
        let mut incompatibilities = Vec::new();
        for attr in &attrs {
            if ctor_type(&attr.constructor).as_deref() == Some("BepInEx.BepInIncompatibility") {
                if attr.fixed_args.len() != 1 || !attr.named_args.is_empty() {
                    return Err("Invalid incompatibility attribute".into());
                }
                let guid = string_arg(&attr.fixed_args[0])?;
                if !valid_guid(&guid) {
                    return Err("Invalid incompatibility GUID".into());
                }
                incompatibilities.push(guid);
                continue;
            }
            if ctor_type(&attr.constructor).as_deref() != Some("BepInEx.BepInDependency") {
                continue;
            }
            if attr.fixed_args.len() != 2 || !attr.named_args.is_empty() {
                return Err("Invalid dependency attribute".into());
            }
            let guid = string_arg(&attr.fixed_args[0])?;
            if !valid_guid(&guid) {
                return Err("Invalid dependency GUID".into());
            }
            let (version_req, hard) = match &attr.fixed_args[1] {
                Arg::String(_) => (Some(string_arg(&attr.fixed_args[1])?), true),
                Arg::Enum(_, value) => match value.as_ref() {
                    Arg::I4(1) => (None, true),
                    Arg::I4(2) => (None, false),
                    _ => return Err("Invalid dependency flags".into()),
                },
                Arg::I4(1) => (None, true),
                Arg::I4(2) => (None, false),
                _ => return Err("Invalid dependency argument".into()),
            };
            dependencies.push(Dependency {
                guid,
                version_req,
                hard,
            });
        }
        found = Some(Metadata {
            guid,
            name,
            version,
            dependencies,
            incompatibilities,
        });
    }
    found.ok_or_else(|| "No BepInEx plugin found".into())
}

pub(crate) fn read_plugin(path: &Path) -> Result<Metadata, String> {
    let bytes = read_bounded(path, MAX_DLL)?;
    parse_metadata(&bytes)
}

pub(crate) fn read_package(source: &Path) -> Result<(Metadata, Vec<u8>, String), String> {
    let filename = source
        .file_name()
        .and_then(|x| x.to_str())
        .ok_or("Invalid package filename")?;
    if filename.to_ascii_lowercase().ends_with(".dll") {
        let leaf = dll_leaf(filename)?;
        let bytes = read_bounded(source, MAX_DLL)?;
        let metadata = parse_metadata(&bytes)?;
        return Ok((metadata, bytes, leaf));
    }
    if !filename.to_ascii_lowercase().ends_with(".zip") {
        return Err("Expected DLL or ZIP".into());
    }
    let bytes = read_bounded(source, MAX_ARCHIVE)?;
    let mut zip =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Invalid ZIP: {e}"))?;
    if zip.len() > MAX_ENTRIES {
        return Err("Too many ZIP entries".into());
    }
    let mut names = HashSet::new();
    let mut total = 0u64;
    let mut plugin = None;
    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| format!("Invalid ZIP entry: {e}"))?;
        let name = entry.name().to_owned();
        let normalized = name.trim_end_matches('/');
        if name.starts_with('/')
            || normalized.is_empty()
            || normalized.split('/').any(|c| !valid_component(c))
        {
            return Err("Unsafe ZIP path".into());
        }
        if !names.insert(normalized.to_lowercase()) {
            return Err("Duplicate ZIP path".into());
        }
        if let Some(mode) = entry.unix_mode() {
            let kind = mode & 0o170000;
            if kind != 0 && kind != 0o100000 && kind != 0o040000 {
                return Err("ZIP links and special files are unsupported".into());
            }
        }
        total = total.checked_add(entry.size()).ok_or("ZIP too large")?;
        if total > MAX_TOTAL || entry.compressed_size() > MAX_ARCHIVE {
            return Err("ZIP too large".into());
        }
        if entry.is_dir() {
            continue;
        }
        let leaf = normalized.rsplit('/').next().ok_or("Invalid ZIP path")?;
        let lower = leaf.to_ascii_lowercase();
        if lower.ends_with(".dll") {
            if plugin.is_some() {
                return Err("ZIP must contain exactly one DLL".into());
            }
            if entry.size() > MAX_DLL {
                return Err("DLL too large".into());
            }
            let leaf = dll_leaf(leaf)?;
            let mut data = Vec::new();
            (&mut entry)
                .take(MAX_DLL + 1)
                .read_to_end(&mut data)
                .map_err(|e| format!("Invalid DLL entry: {e}"))?;
            if data.len() as u64 > MAX_DLL || data.len() as u64 != entry.size() {
                return Err("Invalid DLL size".into());
            }
            plugin = Some((data, leaf));
        } else {
            if !(lower.ends_with(".txt")
                || lower.ends_with(".md")
                || matches!(
                    lower.as_str(),
                    "readme" | "license" | "licence" | "copying" | "notice"
                ))
            {
                return Err(format!("Unsupported ZIP asset: {name}"));
            }
            // Consume and verify every file, including CRC, without saving it.
            let mut sink = std::io::sink();
            let copied = std::io::copy(&mut (&mut entry).take(MAX_TOTAL + 1), &mut sink)
                .map_err(|e| format!("Invalid documentation entry: {e}"))?;
            if copied > MAX_TOTAL || copied != entry.size() {
                return Err("Invalid documentation size".into());
            }
        }
    }
    let (bytes, leaf) = plugin.ok_or("ZIP contains no DLL")?;
    let metadata = parse_metadata(&bytes)?;
    Ok((metadata, bytes, leaf))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    #[test]
    fn guid_uses_ascii_bepinex_characters() {
        for value in ["com.example-mod_1", "ABC"] {
            assert!(valid_guid(value));
        }
        for value in ["", "has space", "é", "a/b", "a:b"] {
            assert!(!valid_guid(value));
        }
    }
    #[test]
    fn windows_path_components_are_checked() {
        for s in [
            "..", "CON.txt", "lpt1.dll", "foo:bar", "x\\y", "foo.", "AUX",
        ] {
            assert!(!valid_component(s), "{s}");
        }
        assert!(valid_component("My mod.dll"));
    }
    #[test]
    fn real_fixture_reads_metadata() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixture-mod/bin/false/net6.0/NobodyModManager.Fixture.dll");
        if !path.exists() {
            return;
        }
        let (m, data, name) = read_package(&path).unwrap();
        assert_eq!(m.guid, "com.nobodymodmanager.fixture");
        assert_eq!(data, std::fs::read(path).unwrap());
        assert_eq!(name, "NobodyModManager.Fixture.dll");
    }
    #[test]
    fn external_fixtures_read_plugin_and_dependencies() {
        let Some(dir) = std::env::var_os("NMM_FIXTURE_DIR") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        let (plugin, _, _) = read_package(&dir.join("NobodyModManager.Fixture.dll")).unwrap();
        assert_eq!(plugin.guid, "com.nobodymodmanager.fixture");
        let (dependent, _, _) =
            read_package(&dir.join("NobodyModManager.Fixture.Dependent.dll")).unwrap();
        assert_eq!(dependent.guid, "com.nobodymodmanager.fixture.dependent");
        assert!(dependent
            .dependencies
            .iter()
            .any(|d| d.guid == "com.nobodymodmanager.fixture"
                && d.hard
                && d.version_req.as_deref() == Some(">=1.0.0")));
        assert!(dependent
            .dependencies
            .iter()
            .any(|d| d.guid == "com.nobodymodmanager.fixture.missing" && !d.hard));
        let (zipped, _, _) = read_package(&dir.join("Manager-Test-Mod.zip")).unwrap();
        assert_eq!(zipped.guid, plugin.guid);
    }
    #[test]
    #[ignore = "requires 0.4 fixture variants; set NMM_FIXTURE_DIR"]
    fn fixture_incompatibility_and_minimum_version_are_parsed() {
        let dir =
            std::path::PathBuf::from(std::env::var_os("NMM_FIXTURE_DIR").expect("NMM_FIXTURE_DIR"));
        let (base, _, _) = read_package(&dir.join("NobodyModManager.Fixture.dll")).unwrap();
        assert!(base.incompatibilities.is_empty());
        let (conflict, _, _) =
            read_package(&dir.join("NobodyModManager.Fixture.Conflict.dll")).unwrap();
        assert_eq!(conflict.incompatibilities, ["com.nobodymodmanager.fixture"]);
        let (minimum, _, _) =
            read_package(&dir.join("NobodyModManager.Fixture.Minimum.dll")).unwrap();
        assert!(minimum
            .dependencies
            .iter()
            .any(|d| d.guid == base.guid && d.hard && d.version_req.as_deref() == Some(">=1.1.0")));
        assert!(read_package(&dir.join("NobodyModManager.Fixture.Invalid.dll")).is_err());
    }
    #[test]
    fn zip_rejects_traversal_and_extra_assets() {
        for name in ["../evil.dll", "CON.txt", "a.exe", "readme.exe", "a\\b.dll"] {
            let file = tempfile::Builder::new().suffix(".zip").tempfile().unwrap();
            let mut writer = zip::ZipWriter::new(file.reopen().unwrap());
            writer
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"x").unwrap();
            writer.finish().unwrap();
            assert!(read_package(file.path()).is_err(), "{name}");
        }
    }
}
