use clap::Parser;
use std::{
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Args {
    #[arg(short, long)]
    input: String,
}

fn find_squares(coords: Vec<Vec<usize>>) -> u32 {
    let mut num_of_squares = 0;
    for (x0, y_coord_vec) in coords.iter().enumerate() {
        for (i, &y0) in y_coord_vec.iter().enumerate() {
            // found x,y coord pair
            // look for other y's on this row
            for &y1 in y_coord_vec[i + 1..].iter() {
                // looking for squares
                let x1 = x0 + y1 - y0;
                if x1 >= coords.len() {
                    continue;
                }
                // check that square exists for a given (x0,y0), (x0,y1) pair
                let looking_for = [y0, y1];
                if looking_for.iter().all(|lf| coords[x1].contains(lf)) {
                    num_of_squares += 1;
                    println!(
                        "square (x0, y0) = ({}, {}); (x0, y1) = ({}, {}); (x1, y0) = ({}, {}); (x1, y1) = ({}, {});",
                        x0, y0, x0, y1, x1, y0, x1, y1
                    );
                }
            }
        }
    }

    return num_of_squares;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let file_path = args.input;

    let file =
        File::open(&file_path).map_err(|e| format!("Failed to open file {}: {}", file_path, e))?;
    let reader = BufReader::new(file);

    let mut coords: Vec<Vec<usize>> = Vec::new();

    for (i, line) in reader.lines().enumerate() {
        let line_string = line?;
        coords.push(Vec::new());
        for (j, symb) in line_string.chars().enumerate() {
            if symb == '#' {
                coords[i].push(j as usize);
            }
        }
    }

    let num_of_squares = find_squares(coords);
    println!("num of squares {}", num_of_squares);

    Ok(())
}
