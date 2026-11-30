pub fn write_file(file_name: String, text: String, exception: String) {

     let filename = file_name.trim();
     let except = exception.trim();

     std::fs::write(filename, text)
         .expect(except);
}