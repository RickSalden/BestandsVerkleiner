use std::fs;

pub fn create_path(error: String, path: String) {
    fs::create_dir_all(path)
        .expect(&*error);
}