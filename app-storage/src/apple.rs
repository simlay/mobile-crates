use objc2_foundation::{
    NSSearchPathDirectory, NSSearchPathDomainMask, NSSearchPathForDirectoriesInDomains,
};
use std::path::PathBuf;
pub fn container_path(ns_search_path: NSSearchPathDirectory) -> PathBuf {
    let path = unsafe {
        NSSearchPathForDirectoriesInDomains(
            ns_search_path,
            NSSearchPathDomainMask::UserDomainMask,
            true,
        )
    };
    let out = path.firstObject();
    out.map(|i| i.to_string()).unwrap_or_default().into()
}
#[test]
fn get_container() {
    let path = container_path(NSSearchPathDirectory::DocumentDirectory);
    println!("CONTAINER PATH IS : {path:?}");
}
