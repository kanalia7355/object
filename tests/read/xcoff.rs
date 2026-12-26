use object::{Object, ObjectSection};
use std::fs;
use std::path::PathBuf;

#[cfg(feature = "xcoff")]
#[test]
fn xcoff_section_align() {
    let path: PathBuf = ["testfiles", "xcoff", "base32.xcoff"].iter().collect();
    let contents = fs::read(&path).expect("Could not read base32.xcoff");
    let file = object::File::parse(&*contents).expect("Could not parse base32.xcoff");
    // `o_algntext` is 5 and `o_algndata` is 3 in this file, and both hold
    // the log base 2 of the alignment.
    let text = file
        .section_by_name(".text")
        .expect("Could not find .text section in base32.xcoff");
    assert_eq!(text.align(), 32);
    let data = file
        .section_by_name(".data")
        .expect("Could not find .data section in base32.xcoff");
    assert_eq!(data.align(), 8);
}
