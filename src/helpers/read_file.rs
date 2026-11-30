pub fn read_file(exception: String, name: String) -> String {
    let except = exception.trim();
    let filename = name.trim();

    let text = std::fs::read_to_string(filename.to_owned()).expect(except);
    text
}
