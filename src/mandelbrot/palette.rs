// Copyright 2026 Yabe Kazuhiro

pub fn rgba_for_round(round: usize) -> [u8; 4] {
    let section_size = 256_usize;
    let color_table: [(usize, usize, usize); 5] = [
        (0x00, 0x00, 0x80),
        (0x00, 0xff, 0x00),
        (0xff, 0xff, 0x00),
        (0x00, 0xff, 0xff),
        (0x00, 0x00, 0xff),
    ];

    let table_number = (round / section_size) % color_table.len();
    let next_table_number = (table_number + 1) % color_table.len();
    let color_index = round % section_size;

    let (r0, g0, b0) = color_table[table_number];
    let (r1, g1, b1) = color_table[next_table_number];
    let interporation =
        |a, b| (((a * (section_size - color_index) + b * color_index) / section_size) & 0xff) as u8;

    let r = interporation(r0, r1);
    let g = interporation(g0, g1);
    let b = interporation(b0, b1);

    [r, g, b, 0xff]
}

