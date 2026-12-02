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

fn solve_program(robot_program: String) -> Result<u64, Box<dyn std::error::Error>> {
    let robot_pattern = "roygbv";
    let mut robot_iterator = robot_pattern.chars().cycle();
    robot_iterator.next(); // advance one to prime it
    let mut dist_traveled = 0;

    // println!("PROGRAM:");
    // println!("{}", robot_program);

    for next_inst in robot_program.chars().into_iter() {
        loop {
            let next_waypoint = robot_iterator
                .next()
                .ok_or("Cycle iterator not expected to end!")?;
            dist_traveled += 1;
            // println!("next_waypoint: {}", next_waypoint);

            if next_waypoint == next_inst {
                // println!("FOUND");
                break;
            }
        }
    }

    Ok(dist_traveled)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let file_path = args.input;

    let file =
        File::open(&file_path).map_err(|e| format!("Failed to open file {}: {}", file_path, e))?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let robot_program = line?;

        let lenght = solve_program(robot_program)?;
        println!("Total distance: {}", lenght);
    }

    Ok(())
}
