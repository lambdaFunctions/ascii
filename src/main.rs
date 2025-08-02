use std::env;

use image::{DynamicImage, GenericImageView, Rgba, imageops::FilterType};

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = if args.len() < 2 {
        eprintln!("Warning: no image path provided, using default 'house.png'");
        "house.png"
    } else {
        &args[1]
    };

    let image = image::open(path).unwrap_or_else(|e| {
        eprintln!("Failed to open image: {e}");
        std::process::exit(1);
    });

    let Some((term_width, term_height)) = term_size::dimensions() else {
        eprintln!("[!] Could not get terminal size to adjust image to ASCII");
        return;
    };

    let image = resize_for_terminal(image, term_width as u32, term_height as u32);
    let (width, _) = image.dimensions();
    let pixels: Vec<Rgba<u8>> = image.pixels().map(|(_, _, p)| p).collect();

    pixels_to_ascii(&pixels, width);
}

fn resize_for_terminal(image: DynamicImage, term_width: u32, term_height: u32) -> DynamicImage {
    let (img_width, img_height) = image.dimensions();

    // Adjust height for terminal character aspect ratio (~2:1 tall)
    let adjusted_height = term_height * 2;

    let scale_x = img_width as f32 / term_width as f32;
    let scale_y = img_height as f32 / adjusted_height as f32;
    let scale = scale_x.max(scale_y);

    let new_width = (img_width as f32 / scale) as u32;
    let new_height = (img_height as f32 / scale) as u32;

    image.resize_exact(new_width, new_height, FilterType::Lanczos3)
}

fn pixels_to_ascii(pixels: &[Rgba<u8>], width: u32) {
    const ASCII_OPTS: &[u8] = b" .:-=+*#%@";

    let mut result = String::with_capacity(pixels.len() + (pixels.len() / width as usize));

    for (i, pixel) in pixels.iter().enumerate() {
        let [r, g, b, _] = pixel.0;

        // ITU-R BT.601 luminance
        let gray = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) as u8;

        let ascii_index = (gray as usize * (ASCII_OPTS.len() - 1)) / 255;
        result.push(ASCII_OPTS[ascii_index] as char);

        if (i + 1) as u32 % width == 0 {
            result.push('\n');
        }
    }

    print!("{result}");
}
