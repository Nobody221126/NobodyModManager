use super::*;

pub struct PreparedUpdate {
    pub mod_name: String,
    pub old_version: String,
    pub new_version: String,
    home: PathBuf,
    id: String,
    path: PathBuf,
    baseline: [u8; 32],
    bytes: Vec<u8>,
}

fn find(home: &Path, id: &str) -> Result<Entry, String> {
    valid_id(id)?;
    no_link(home)?;
    inventory(home)?
        .remove(id)
        .ok_or_else(|| format!("Installed mod not found: {id}"))
}

fn fingerprint(path: &Path) -> Result<[u8; 32], String> {
    required_file(path)?;
    let mut file = fs::File::open(path).map_err(|e| err("Cannot open installed mod", e))?;
    let mut digest = Sha256::new();
    std::io::copy(&mut file, &mut digest).map_err(|e| err("Cannot read installed mod", e))?;
    Ok(digest.finalize().into())
}

pub fn prepare_update(home: &Path, id: &str, source: &Path) -> Result<PreparedUpdate, String> {
    let _lock = platform::lock_home(home)?;
    let entry = find(home, id)?;
    required_file(source)?;
    let (new, bytes, leaf) = packages::read_package(source)?;
    if !valid_leaf(&leaf) {
        return Err("Invalid or reserved plugin filename".into());
    }
    let old = entry.metadata;
    if new.guid != old.guid {
        return Err(format!(
            "Update GUID {} does not match installed GUID {}",
            new.guid, old.guid
        ));
    }
    let old_version = plugin_version(&old.version).ok_or("Invalid installed version")?;
    let new_version = plugin_version(&new.version).ok_or("Invalid update version")?;
    if !new_version.cmp_precedence(&old_version).is_gt() {
        return Err(format!(
            "Update version {} must be newer than installed version {}. Choose a newer package.",
            new.version, old.version
        ));
    }
    Ok(PreparedUpdate {
        mod_name: display_name(id, &old.name),
        old_version: old.version,
        new_version: new.version,
        home: fs::canonicalize(home).map_err(|e| err("Cannot resolve manager directory", e))?,
        id: id.into(),
        baseline: fingerprint(&entry.path)?,
        path: entry.path,
        bytes,
    })
}

pub fn apply_update(home: &Path, update: PreparedUpdate) -> Result<(), String> {
    let _lock = platform::lock_home(home)?;
    let current = find(home, &update.id)?;
    if fs::canonicalize(home).map_err(|e| err("Cannot resolve manager directory", e))?
        != update.home
        || current.path != update.path
        || fingerprint(&current.path)? != update.baseline
    {
        return Err("Installed mod changed since preview. Select the update again.".into());
    }
    // Keep temporary files outside catalog so an interrupted update leaves the old entry readable.
    let temp = home.join(format!(".nmm-update-{}.tmp", unique()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| err("Cannot create update staging", e))?;
        file.write_all(&update.bytes)
            .and_then(|_| file.sync_all())
            .map_err(|e| err("Cannot write update", e))?;
        drop(file);
        replace_file(&temp, &current.path).map_err(|e| err("Cannot replace installed mod", e))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

pub fn remove_mod(home: &Path, id: &str) -> Result<(), String> {
    let _lock = platform::lock_home(home)?;
    valid_id(id)?;
    no_link(home)?;
    let all = inventory(home)?;
    let entry = all
        .get(id)
        .ok_or_else(|| format!("Installed mod not found: {id}"))?;
    let mut settings = load_settings(home)?;
    if let Some(dependent) = settings
        .enabled
        .iter()
        .filter(|enabled| enabled.as_str() != id)
        .filter_map(|enabled| all.get(enabled))
        .find(|mod_entry| {
            mod_entry
                .metadata
                .dependencies
                .iter()
                .any(|dep| dep.hard && dep.guid == id)
        })
    {
        return Err(format!(
            "Cannot remove {}. Enabled mod {} requires it. Disable that mod first.",
            entry.label(),
            dependent.label()
        ));
    }

    let parent = entry.path.parent().ok_or("Invalid installed path")?;
    let leaf = entry.path.file_name().ok_or("Invalid installed filename")?;
    let in_catalog = parent.parent() == Some(home.join("catalog").as_path());
    let source = if in_catalog { parent } else { &entry.path };
    let trash = home.join(format!(".nmm-remove-{}", unique()));
    // Persist deselection first. If interrupted, the installed package is either disabled or absent.
    let was_enabled = settings.enabled.remove(id);
    if was_enabled {
        save_settings(home, &settings)?;
    }
    if let Err(error) = fs::rename(source, &trash) {
        if was_enabled {
            settings.enabled.insert(id.into());
            save_settings(home, &settings).map_err(|restore| format!(
                "Could not remove the package ({error}). It remains installed but disabled because the selection could not be restored ({restore})."
            ))?;
        }
        return Err(err("Cannot remove installed mod", error));
    }
    let removed_file = if in_catalog {
        trash.join(leaf)
    } else {
        trash.clone()
    };
    fs::remove_file(&removed_file)
        .and_then(|_| {
            if in_catalog {
                fs::remove_dir(&trash)
            } else {
                Ok(())
            }
        })
        .map_err(|error| {
            format!(
                "Mod removed from the launcher, but cleanup failed at {}: {error}",
                trash.display()
            )
        })
}
