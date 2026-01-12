fn main() {
    let x = 0b1011_1101;
    let mask_vectors = vec![
        x & 0xF0,
        x & 0x0F,
        x & 0x10,
        x | 0x80,
        x ^ 0xFF,
    ];

    for mask in mask_vectors {
        println!("Result:{:08b}", mask)
    }
}
