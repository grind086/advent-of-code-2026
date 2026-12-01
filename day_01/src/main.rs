use std::{fs, time::Instant};

use anyhow::Result;
use day_01::*;

fn main() -> Result<()> {
    let inp = fs::read_to_string("./day_01/input/input.txt")?;

    let t0 = Instant::now();
    let part_1 = part_1(&inp)?;
    let part_1_t = t0.elapsed();
    println!("Part 1: {part_1} ({} us)", part_1_t.as_micros());

    let t0 = Instant::now();
    let part_2 = part_2(&inp)?;
    let part_2_t = t0.elapsed();
    println!("Part 2: {part_2} ({} us)", part_2_t.as_micros());
    
    Ok(())
}
