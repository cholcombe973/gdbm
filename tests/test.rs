extern crate gdbm;
extern crate libc;

use std::path::Path;
use std::fs::remove_file;

use libc::{S_IRUSR, S_IWUSR};

#[test]
fn create_test() {
    // Should create a dbm
    let _  = remove_file("test.db");
    let db = gdbm::Gdbm::new(Path::new("test.db"),
                                 0,
                                 gdbm::Open::NEWDB,
                                 S_IRUSR | S_IWUSR)
        .expect("Gdbm::new");
    // Lets write a key/value and then read it back
    let data = "blah".to_string();
    let store_result = db.store("foo", &data, true).expect("store");
    assert_eq!(store_result, true);
    let store_result = db.store("foo", &data, false).expect("store");
    assert_eq!(store_result, false);
    let fetch_result = db.fetch_string("foo").expect("fetch");
    assert_eq!("blah".to_string(), fetch_result);
    drop(db);
    remove_file("test.db").expect("remove_file");
}

#[test]
fn list_test() {
    use std::collections::HashSet;

    let f = tempfile::NamedTempFile::new().unwrap();
    let db = gdbm::Gdbm::new(f.path(),
                                 0,
                                 gdbm::Open::NEWDB,
                                 S_IRUSR | S_IWUSR)
        .expect("Gdbm::new");

    // Empty
    let mut h = HashSet::new();
    for k in db.iter() {
        h.insert(k.unwrap());
    }
    assert_eq!(h.len(), 0);

    // Add 3 elems
    db.store("c", "ccc", false).unwrap();
    db.store("b", "bbb", false).unwrap();
    db.store("a", "aaa", false).unwrap();
    let mut h = HashSet::new();
    for k in db.iter() {
        h.insert(k.unwrap());
    }
    assert_eq!(h, maplit::hashset!{"a".to_string(), "b".to_string(), "c".to_string()});

    // Remove one elem
    db.delete("b").unwrap();
    let mut h = HashSet::new();
    for k in db.iter() {
        dbg!(&k);
        h.insert(k.unwrap());
    }
    assert_eq!(h, maplit::hashset!{"a".to_string(), "c".to_string()});
}