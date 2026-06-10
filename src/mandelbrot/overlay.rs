// Copyright 2026 Yabe Kazuhiro

use font8x8::{UnicodeFonts, BASIC_FONTS};

pub fn draw_text(frame: &mut [u8], width: u32, height: u32, x: usize, y: usize, text: &str) {
    if y >= height as usize || x >= width as usize {
        return;
    }
    for (i, chr) in text.chars().enumerate() {
        let mut frame_index = 4 * (x + (i * 9) + (y * width as usize));
        if chr != ' ' {
            if let Some(glyph) = BASIC_FONTS.get(chr) {
                for bitmap in &glyph {
                    for bit in 0..8 {
                        match *bitmap & 1 << bit {
                            0 => (),
                            _ => {
                                let font_white: [u8; 12] = [
                                    0xb0, 0xb0, 0xb0, 0xff, // white
                                    0x00, 0x00, 0x00, 0xff, // black
                                    0x00, 0x00, 0x00, 0xff, // black
                                ];

                                let pos = frame_index + (4 * bit);
                                let pixel = &mut frame[pos..(pos + 12)];
                                pixel.copy_from_slice(&font_white);

                                let font_black: [u8; 12] = [
                                    0x00, 0x00, 0x00, 0xff, // black
                                    0x00, 0x00, 0x00, 0xff, // black
                                    0x00, 0x00, 0x00, 0xff, // black
                                ];

                                let pos = frame_index + (4 * (bit + width as usize));
                                let pixel = &mut frame[pos..(pos + 12)];
                                pixel.copy_from_slice(&font_black);

                                let pos = frame_index + (4 * (bit + (2 * width) as usize));
                                let pixel = &mut frame[pos..(pos + 12)];
                                pixel.copy_from_slice(&font_black);
                            }
                        }
                    }
                    frame_index += 4 * width as usize;
                }
            }
        }
    }
}
