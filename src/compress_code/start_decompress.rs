use crate::compress_code;
use crate::structs::decompress_info::DecompressInfo;

pub fn decompress(data: DecompressInfo) {
    let bits = compress_code::bite_to_byte::bytes_to_bite(&data);
    compress_code::decode_binary_file::main(bits, data);
}


