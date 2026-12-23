use clap::Parser;
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Args {
    #[arg(short, long)]
    input: String,
}

fn find_unrotated_squares(coords: Vec<Vec<usize>>) -> u32 {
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
                }
            }
        }
    }

    return num_of_squares;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Vec2d {
    x: i64,
    y: i64,
}

impl Vec2d {
    fn displacement(self, other: Self) -> Self {
        return Self {
            x: other.x - self.x,
            y: other.y - self.y,
        };
    }

    fn rotate_plus_90(self) -> Self {
        return Self {
            x: -self.y,
            y: self.x,
        };
    }

    fn rotate_minus_90(self) -> Self {
        return Self {
            x: self.y,
            y: -self.x,
        };
    }

    fn translate(self, other: Self) -> Self {
        return Self {
            x: self.x + other.x,
            y: self.y + other.y,
        };
    }
}

/// rotated squares are defined by 2 points
/// a (x0, y0) => upper right
/// b (x1, y1) => upper left
///
fn find_rotated_squares(pts: Vec<Vec2d>, pts_idx: HashSet<Vec2d>, grid_sz: i64) -> u32 {
    let mut num_of_squares = 0;
    let mut num_rotated_squares = 0;

    // for all pairs of points
    for (i, p1) in pts.iter().enumerate() {
        for &p2 in pts[i + 1..].iter() {
            let displacement_vec = p1.displacement(p2);
            let translate_vec = match (p1, p2) {
                (p1, p2) if p1.y < p2.y => displacement_vec.rotate_minus_90(),
                (p1, p2) if p1.y > p2.y => displacement_vec.rotate_plus_90(),
                (p1, p2) if p1.y == p2.y => continue,
                (_, _) => panic!("How did we get here?"),
            };

            let p3 = p1.translate(translate_vec);
            let p4 = p2.translate(translate_vec);

            // println!("square {:?}, {:?}, {:?}, {:?}", p1, p2, p3, p4);
            // println!("disp {:?}", displacement_vec);

            if pts_idx.contains(&p3) && pts_idx.contains(&p4) {
                num_of_squares += 1;
                if p1.x != p2.x {
                    num_rotated_squares += 1;
                }
            }
        }
    }

    // rotated squares are double counted
    num_of_squares - num_rotated_squares / 2
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let file_path = args.input;

    let file =
        File::open(&file_path).map_err(|e| format!("Failed to open file {}: {}", file_path, e))?;
    let reader = BufReader::new(file);

    let mut coords: Vec<Vec<usize>> = Vec::new();
    let mut pts: Vec<Vec2d> = Vec::new();
    let mut pts_idx: HashSet<Vec2d> = HashSet::new();

    for (i, line) in reader.lines().enumerate() {
        let line_string = line?;
        coords.push(Vec::new());
        for (j, symb) in line_string.chars().enumerate() {
            if symb == '#' {
                coords[i].push(j as usize);
                let v = Vec2d {
                    x: i as i64,
                    y: j as i64,
                };
                pts.push(v);
                pts_idx.insert(v);
            }
        }
    }

    // let num_of_squares = find_unrotated_squares(coords);
    // println!("num of unrotated squares {}", num_of_squares);

    let num_of_squares = find_rotated_squares(pts, pts_idx, coords.len() as i64);
    println!("num of all squares {}", num_of_squares);

    Ok(())
}
