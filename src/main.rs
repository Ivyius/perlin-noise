mod numrs;

use numrs::*;

use image::{RgbImage, Rgb};

use rand::prelude::*;
use rand::rngs::SmallRng;
use rand::seq::SliceRandom;

const TABLE_SIZE: usize = 1024;

#[derive(Debug, Clone)]
struct Permutation {
    perm: [usize; TABLE_SIZE],
    //octaves: usize,
}

impl Permutation {
    fn new() -> Self {
        let mut perm = [0; TABLE_SIZE];

        for i in 0..TABLE_SIZE {
            perm[i] = i;
        }

        Self {
            perm,
        }
    }
}

fn fade(f: f32) -> f32 {
    6.0 * f.powf(5.0) - 15.0 * f.powf(4.0) + 10.0 * f.powf(3.0)
}


fn perlin(x: Vec<Vec<f32>>, y: Vec<Vec<f32>>, seed: &mut SmallRng, octaves: usize, persistence: f32) -> Vec<Vec<f32>> {
    let mut ptable = Permutation::new();
    ptable.perm.shuffle(seed);

    let p_stacked = stack_and_flatten(ptable.perm, ptable.perm);

    let mut result = vec![vec![0.0; x[0].len()]; x.len()];
    let mut max_amplitude = 0.0;

    for octave in 0..octaves {
        let frequency = 2.0_f32.powi(octave as i32);
        let amplitude = persistence.powi(octave as i32);
        max_amplitude += amplitude;

        for i in 0..x.len() {
            for j in 0..x[0].len() {
                let xi = (x[i][j] * frequency).floor();
                let yi = (y[i][j] * frequency).floor();

                let xg = x[i][j] * frequency - xi;
                let yg = y[i][j] * frequency - yi;

                let xf = fade(xg);
                let yf = fade(yg);

                let n00 = gradient(p_stacked[p_stacked[xi as usize % TABLE_SIZE] + yi as usize % TABLE_SIZE], xg, yg);
                let n01 = gradient(p_stacked[p_stacked[xi as usize % TABLE_SIZE] + (yi as usize + 1) % TABLE_SIZE], xg, yg - 1.0);
                let n11 = gradient(p_stacked[(p_stacked[(xi as usize + 1) % TABLE_SIZE] + (yi as usize + 1) % TABLE_SIZE) % TABLE_SIZE], xg - 1.0, yg - 1.0);
                let n10 = gradient(p_stacked[(p_stacked[(xi as usize + 1) % TABLE_SIZE] + yi as usize % TABLE_SIZE) % TABLE_SIZE], xg - 1.0, yg);

                let x1 = lerp(n00, n10, xf);
                let x2 = lerp(n01, n11, xf);
                result[i][j] += lerp(x1, x2, yf) * amplitude;
            }
        }
    }

    for i in 0..x.len() {
        for j in 0..x[0].len() {
            result[i][j] /= max_amplitude;  // Normalize the result
        }
    }

    result
}

fn lerp(a: f32, b: f32, x: f32) -> f32 {
    a + x * (b - a)
}

fn gradient(c: usize, x: f32, y: f32) -> f32 {
    let vectors: [(i8, i8); 4] = [
        (0, 1),
        (0, -1),
        (1, 0),
        (-1, 0)
    ];

    // Because we are using modulo operator, we will never have any kind
    // of remainder greater than 4. Thus, we can safely make this value
    // to one of the 4 vector points.
    let gradient_co = vectors[c % 4];

    return (gradient_co.0 as f32) * x + (gradient_co.1 as f32) * y;
}

fn create_image(perlin: Vec<Vec<f32>>, filename: &str) {
    let mut img = RgbImage::new(perlin[0].len() as u32, perlin.len() as u32);

    for (i, row) in perlin.iter().enumerate() {
        for (j, &value) in row.iter().enumerate() {
            // Normalize the values from [-1, 1] to [0, 255] so each so we can
            // do RGB(255, 255, 255) as it is an 8 bit integer.
            let p_value = ((value + 1.0) * 127.5).clamp(0.0, 255.0) as u8;
            img.put_pixel(j as u32, i as u32, Rgb([40, 19, p_value]));
        }
    }

    if let Ok(_) = img.save(filename) {
        println!("Wrote noise texture => {}", filename);
    } else {
        eprintln!("error: could not produce file");
    }
}

fn main() {
    let lin         = linspace(0.0, 2.0, 400);
    let (x, y)      = meshgrid(&lin, &lin);

    let seed: u64   = 1293786;
    let mut rng     = SmallRng::seed_from_u64(seed);

    let octaves     = 7;
    let persistence = 0.67;
    let per = perlin(x, y, &mut rng, octaves, persistence);

    create_image(per, "perlin_noise.png");
}
