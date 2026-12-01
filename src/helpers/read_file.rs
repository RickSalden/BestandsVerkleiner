pub fn read_file(exception: String, name: String) -> String {
    let except = exception.trim();
    let filename = name.trim();

    let text = std::fs::read_to_string(filename.to_owned()).expect(except);
    text
}

pub fn read_file_bytes(error: String, path: String) -> Vec<u8> {
    let error = error.trim();
    let path = path.trim();
    std::fs::read(path).expect(&error)
}