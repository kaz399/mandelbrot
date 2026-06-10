// Copyright 2026 Yabe Kazuhiro

use font8x8::{UnicodeFonts, BASIC_FONTS};

pub fn draw_text(frame: &mut [u8], width: u32, height: u32, x: usize, y: usize, text: &str) {
    let w = width as usize;
    let h = height as usize;

    // 1. Vertical boundary check:
    // Each character is 8 pixels high, and we write outline shadow up to y + 2.
    // So we need at least y + 10 vertical pixels.
    if y + 10 > h {
        return;
    }

    // 2. Horizontal boundary check:
    // Each character requires 8 pixels + 2 pixels shadow = 10 pixels width.
    if w < x + 10 {
        return;
    }

    // Calculate the maximum number of characters that can fit in the remaining width.
    // x + i * 9 + 10 <= w  =>  i * 9 <= w - x - 10  =>  i <= (w - x - 10) / 9
    let max_chars = ((w - x - 10) / 9) + 1;

    for (i, chr) in text.chars().take(max_chars).enumerate() {
        if chr == ' ' {
            continue;
        }

        let mut frame_index = 4 * (x + (i * 9) + (y * w));
        if let Some(glyph) = BASIC_FONTS.get(chr) {
            for bitmap in &glyph {
                for bit in 0..8 {
                    if *bitmap & (1 << bit) != 0 {
                        // 1. Draw main white pixel (1 pixel, 4 bytes)
                        // Under normal circumstances, outline uses 12 bytes (3 pixels).
                        // Since we pre-validated character boundaries, we can write safely.
                        let font_white: [u8; 12] = [
                            0xb0, 0xb0, 0xb0, 0xff, // white
                            0x00, 0x00, 0x00, 0xff, // black
                            0x00, 0x00, 0x00, 0xff, // black
                        ];
                        let pos = frame_index + (4 * bit);
                        frame[pos..(pos + 12)].copy_from_slice(&font_white);

                        // 2. Draw black shadows on the rows below
                        let font_black: [u8; 12] = [
                            0x00, 0x00, 0x00, 0xff, // black
                            0x00, 0x00, 0x00, 0xff, // black
                            0x00, 0x00, 0x00, 0xff, // black
                        ];
                        let pos_row1 = frame_index + (4 * (bit + w));
                        frame[pos_row1..(pos_row1 + 12)].copy_from_slice(&font_black);

                        let pos_row2 = frame_index + (4 * (bit + (2 * w)));
                        frame[pos_row2..(pos_row2 + 12)].copy_from_slice(&font_black);
                    }
                }
                frame_index += 4 * w;
            }
        }
    }
}

