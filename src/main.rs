use image::{GenericImageView, ImageReader, Pixel};
use rayon::prelude::*;
use std::{
    default,
    env::{self, current_dir},
    error::Error,
};

//0 < COLORS <= SENSITIVITY
//SENSITIVITY > 2
const COLORS: u8 = 24;
const SENSITIVITY: usize = 24;

#[derive(default::Default, Clone)]
struct ColorBin {
    pixel_ct: u64,
    r: u64,
    g: u64,
    b: u64,
}

impl ColorBin {
    fn add_pixel(&mut self, pixel: (u32, u32, image::Rgba<u8>)) -> Result<(), &'static str> {
        let &[r, g, b, _] = pixel.2.channels() else {
            return Err("Pixel was not RGBA");
        };

        self.r += r as u64;
        self.g += g as u64;
        self.b += b as u64;
        self.pixel_ct += 1;

        Ok(())
    }

    fn color_avg(&self) -> (u64, u64, u64) {
        if self.pixel_ct == 0 {
            return (0, 0, 0);
        };
        (
            self.r / self.pixel_ct,
            self.g / self.pixel_ct,
            self.b / self.pixel_ct,
        )
    }

    fn merge(&mut self, other: &Self) {
        self.r += other.r;
        self.g += other.g;
        self.b += other.b;
        self.pixel_ct += other.pixel_ct;
    }
}

fn theme_from_image(arg: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let mut theme: Vec<String> = vec![];
    let in_path = std::path::Path::new(arg);
    let pathstr = if in_path.is_absolute() {
        in_path.to_path_buf()
    } else {
        current_dir()?.join(in_path)
    };
    print!("{:?}", pathstr);

    let img = ImageReader::open(pathstr)?.decode()?;

    //bin colors

    let pixels: Vec<_> = img.pixels().collect();

    let mut final_bins = pixels
        .into_par_iter()
        .fold(
            || vec![ColorBin::default(); SENSITIVITY + 2],
            |mut local_bins, pixel| {
                let hsv = rgb_to_hsv(pixel.2.channels()).expect("Flawed RGBA value in image");

                //bin by hue
                if hsv.2 < 0.15 {
                    local_bins[SENSITIVITY + 1]
                        .add_pixel(pixel)
                        .unwrap_or_else(|_| {
                            panic!("Failed to add pixel to bin {}", SENSITIVITY + 1)
                        });
                } else if hsv.1 < 0.10 {
                    local_bins[SENSITIVITY]
                        .add_pixel(pixel)
                        .unwrap_or_else(|_| panic!("Failed to add pixel to bin {}", SENSITIVITY));
                } else {
                    let bin_n: usize = (((hsv.0 / 360.0) * SENSITIVITY as f64).floor()
                        % SENSITIVITY as f64) as usize;
                    local_bins[bin_n]
                        .add_pixel(pixel)
                        .unwrap_or_else(|_| panic!("Failed to add pixel to bin {}", bin_n));
                }
                local_bins
            },
        )
        .reduce(
            || vec![ColorBin::default(); SENSITIVITY + 2],
            |mut bin_a, bin_b| {
                for (a, b) in bin_a.iter_mut().zip(bin_b.iter()) {
                    a.merge(b);
                }
                bin_a
            },
        );

    final_bins.sort_by(|a, b| (b.pixel_ct).cmp(&a.pixel_ct));

    for color in &final_bins[0..(COLORS + 1) as usize] {
        let tup = color.color_avg();
        theme.push(format!("#{:02x}{:02x}{:02x}", tup.0, tup.1, tup.2));
    }

    Ok(theme)
}

/*
*

*/
fn rgb_to_hsv(rgba: &[u8]) -> Option<(f64, f64, f64, f64)> {
    let &[r, g, b, a] = rgba else {
        return None;
    };

    let r_prime = r as f64 / 255.0;
    let g_prime = g as f64 / 255.0;
    let b_prime = b as f64 / 255.0;
    let alpha = a as f64 / 255.0;

    let max = r_prime.max(g_prime).max(b_prime);
    let min = r_prime.min(g_prime).min(b_prime);
    let delta = max - min;

    let v = max;
    let s = if max == 0.0 { 0.0 } else { delta / max };

    let mut h = 0.0;
    if delta > 0.0 {
        if max == r_prime {
            h = ((g_prime - b_prime) / delta) % 6.0;
        } else if max == g_prime {
            h = ((b_prime - r_prime) / delta) + 2.0;
        } else {
            h = ((r_prime - g_prime) / delta) + 4.0;
        }
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
    }

    Some((h, s, v, alpha))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        for item in &theme_from_image(&args[1])? {
            println!("{}", item)
        }
    } else {
        println!("No image provided");
    }
    Ok(())
}
