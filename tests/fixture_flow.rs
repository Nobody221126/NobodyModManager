use nobody_mod_manager::{
    apply_update, compatibility, import_mod, list_mods, load_settings, prepare_update, remove_mod,
    save_settings, Settings,
};
use std::{fs, io::Write, path::PathBuf};
use tempfile::tempdir;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

const FIXTURE: &str = "NobodyModManager.Fixture.dll";
const CONFLICT: &str = "NobodyModManager.Fixture.1.1.0.dll";
const INCOMPATIBLE: &str = "NobodyModManager.Fixture.Conflict.dll";
const MINIMUM: &str = "NobodyModManager.Fixture.Minimum.dll";
const GUID: &str = "com.nobodymodmanager.fixture";
const MINIMUM_GUID: &str = "com.nobodymodmanager.fixture.minimum";
const INCOMPATIBLE_GUID: &str = "com.nobodymodmanager.fixture.conflict";

fn fixture_input(name: &str) -> PathBuf {
    PathBuf::from(
        std::env::var_os("NMM_FIXTURE_DIR").expect("Set NMM_FIXTURE_DIR to the fixture DLL folder"),
    )
    .join(name)
}

#[test]
fn rejected_zip_leaves_the_catalog_unchanged() {
    let home = tempdir().unwrap();
    let zip_path = home.path().join("outside.zip");
    let mut zip = ZipWriter::new(fs::File::create(&zip_path).unwrap());
    zip.start_file("../outside.dll", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"not a plugin").unwrap();
    zip.finish().unwrap();

    assert!(import_mod(home.path(), &zip_path).is_err());
    assert!(!home.path().join("catalog").exists());
    assert!(!home.path().join("settings.toml").exists());
}

#[test]
#[ignore = "requires a compiled BepInEx test plugin; set NMM_FIXTURE_DIR"]
fn imports_the_same_plugin_from_dll_and_zip_into_separate_catalogs() {
    let original = fixture_input(FIXTURE);
    let dll = fs::read(&original).unwrap();
    let scratch = tempdir().unwrap();
    let archive_path = scratch.path().join("manager-test-mod.zip");
    let mut zip = ZipWriter::new(fs::File::create(&archive_path).unwrap());
    zip.start_file(
        format!("Test Mod release/BepInEx/plugins/{FIXTURE}"),
        SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(&dll).unwrap();
    zip.start_file("README.md", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"Inert metadata test plugin").unwrap();
    zip.finish().unwrap();

    for input in [original, archive_path] {
        let home = tempdir().unwrap();
        let added = import_mod(home.path(), &input).unwrap();
        assert_eq!(
            (&*added.id, &*added.name, &*added.version),
            (GUID, "Manager Test Mod", "1.0.0")
        );
        assert!(!load_settings(home.path()).unwrap().enabled.contains(GUID));

        let mut settings = Settings::default();
        settings.enabled.insert(GUID.into());
        save_settings(home.path(), &settings).unwrap();
        let _ = import_mod(home.path(), &input).unwrap();

        let mods = list_mods(home.path()).unwrap();
        let matching = mods
            .iter()
            .filter(|entry| entry.id == GUID)
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 1);
        assert!(matching[0].available);
        assert_eq!(load_settings(home.path()).unwrap(), settings);
    }
}

#[test]
#[ignore = "requires the two compiled fixture versions; set NMM_FIXTURE_DIR"]
fn stops_a_conflicting_guid_without_replacing_the_imported_version() {
    let home = tempdir().unwrap();
    import_mod(home.path(), &fixture_input(FIXTURE)).unwrap();

    let error = import_mod(home.path(), &fixture_input(CONFLICT)).unwrap_err();
    assert!(error.contains(GUID), "{error}");
    let mods = list_mods(home.path()).unwrap();
    assert_eq!(
        mods.iter().find(|entry| entry.id == GUID).unwrap().version,
        "1.0.0"
    );
}

#[test]
#[ignore = "requires compiled 0.4 test plugins; set NMM_FIXTURE_DIR"]
fn installed_update_preserves_selection_and_remove_checks_dependents() {
    let home = tempdir().unwrap();
    let home = home.path();
    import_mod(home, &fixture_input(FIXTURE)).unwrap();
    import_mod(home, &fixture_input(MINIMUM)).unwrap();
    let mut settings = Settings::default();
    settings.enabled.extend([GUID.into(), MINIMUM_GUID.into()]);
    save_settings(home, &settings).unwrap();

    let report = compatibility(home, &settings).unwrap();
    assert_eq!(report.issues.len(), 1);
    assert_eq!(report.issues[0].mod_ids, [MINIMUM_GUID, GUID]);
    assert!(report.issues[0].message.contains(">=1.1.0"));
    assert!(report.load_order.is_empty());
    assert!(prepare_update(home, GUID, &fixture_input(MINIMUM))
        .err()
        .unwrap()
        .contains("does not match"));
    assert!(prepare_update(home, GUID, &fixture_input(FIXTURE))
        .err()
        .unwrap()
        .contains("must be newer"));

    let zip_path = home.join("update.zip");
    let mut zip = ZipWriter::new(fs::File::create(&zip_path).unwrap());
    zip.start_file(CONFLICT, SimpleFileOptions::default())
        .unwrap();
    zip.write_all(&fs::read(fixture_input(CONFLICT)).unwrap())
        .unwrap();
    zip.finish().unwrap();
    let update = prepare_update(home, GUID, &zip_path).unwrap();
    assert_eq!(
        (&*update.old_version, &*update.new_version),
        ("1.0.0", "1.1.0")
    );
    drop(update); // Cancel preview.
    assert_eq!(
        list_mods(home)
            .unwrap()
            .into_iter()
            .find(|m| m.id == GUID)
            .unwrap()
            .version,
        "1.0.0"
    );
    let stale = prepare_update(home, GUID, &zip_path).unwrap();
    apply_update(home, prepare_update(home, GUID, &zip_path).unwrap()).unwrap();
    assert!(apply_update(home, stale)
        .unwrap_err()
        .contains("changed since preview"));
    assert_eq!(load_settings(home).unwrap(), settings);
    assert_eq!(
        list_mods(home)
            .unwrap()
            .into_iter()
            .find(|m| m.id == GUID)
            .unwrap()
            .version,
        "1.1.0"
    );
    let report = compatibility(home, &settings).unwrap();
    assert!(report.issues.is_empty());
    assert_eq!(report.load_order.len(), 1);
    assert_eq!(
        (
            &*report.load_order[0].before_id,
            &*report.load_order[0].after_id
        ),
        (GUID, MINIMUM_GUID)
    );

    assert!(remove_mod(home, GUID)
        .unwrap_err()
        .contains("Manager Test Minimum Mod"));
    assert_eq!(load_settings(home).unwrap(), settings);
    settings.enabled.remove(MINIMUM_GUID);
    save_settings(home, &settings).unwrap();
    remove_mod(home, GUID).unwrap();
    assert!(!load_settings(home).unwrap().enabled.contains(GUID));
    assert!(list_mods(home).unwrap().into_iter().all(|m| m.id != GUID));
}

#[test]
#[ignore = "requires compiled 0.4 test plugins; set NMM_FIXTURE_DIR"]
fn one_sided_declaration_blocks_only_when_both_plugins_are_enabled() {
    let home = tempdir().unwrap();
    let home = home.path();
    import_mod(home, &fixture_input(FIXTURE)).unwrap();
    import_mod(home, &fixture_input(INCOMPATIBLE)).unwrap();
    let mut settings = Settings::default();
    settings.enabled.insert(GUID.into());
    assert!(compatibility(home, &settings).unwrap().issues.is_empty());
    settings.enabled.insert(INCOMPATIBLE_GUID.into());
    let report = compatibility(home, &settings).unwrap();
    assert_eq!(report.issues.len(), 1);
    assert_eq!(report.issues[0].mod_ids, [GUID, INCOMPATIBLE_GUID]);
    assert!(report.issues[0]
        .message
        .contains("declared incompatible by Manager Test Conflict Mod"));
    assert!(report.load_order.is_empty());
}
