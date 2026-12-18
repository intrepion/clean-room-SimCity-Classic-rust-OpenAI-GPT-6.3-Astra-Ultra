use ebbstreet_engine::City;
use ebbstreet_storage::{load, save_new};

#[test]
fn saving_another_timeline_never_replaces_the_original() {
    let path = std::env::temp_dir().join(format!("ebbstreet-{}-storage.json", std::process::id()));
    let original = City::new(10);
    save_new(&original, &path).unwrap();
    let second = save_new(&City::new(42), &path).unwrap_err();
    assert_eq!(second.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(load(&path).unwrap(), original);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn corrupted_city_files_are_reported_as_invalid_data() {
    let error = load(std::path::Path::new("../../Cargo.toml")).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn a_snapshot_with_trailing_data_cannot_bypass_the_read_limit() {
    let path =
        std::env::temp_dir().join(format!("ebbstreet-{}-oversized.json", std::process::id()));
    let mut copy = City::new(1).save();
    copy.push_str(&" ".repeat(4_194_305 - copy.len()));
    std::fs::write(&path, copy).unwrap();
    assert_eq!(
        load(&path).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    std::fs::remove_file(path).unwrap();
}
