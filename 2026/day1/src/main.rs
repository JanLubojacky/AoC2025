use clap::Parser;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Args {
    #[arg(short, long)]
    input: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let file_path = args.input;

    let file =
        File::open(&file_path).map_err(|e| format!("Failed to open file {}: {}", file_path, e))?;
    let reader = BufReader::new(file);

    let mut val_counts: HashMap<u64, u64> = HashMap::new();

    for line in reader.lines() {
        let line_str = line.ok().unwrap();
        let id = line_str.parse::<u64>().ok().unwrap();

        val_counts.entry(id).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut val_counts_vec: Vec<(u64, u64)> = val_counts.into_iter().collect();
    val_counts_vec.sort_by(|a, b| b.1.cmp(&a.1));

    // println!("{:?}", val_counts_vec);

    let three_most_common = &val_counts_vec[..3];
    let three_least_common = &val_counts_vec[val_counts_vec.len() - 3..];

    // println!("{:?}", three_most_common);
    // println!("{:?}", three_least_common);

    let tmc_id_mult = three_most_common.iter().fold(1, |acc, num| acc * num.0);
    let tlc_id_mult = three_least_common.iter().fold(1, |acc, num| acc * num.0);

    println!("Part 1: {}", tmc_id_mult);
    println!("Part 2: {}", tlc_id_mult);

    Ok(())
}
