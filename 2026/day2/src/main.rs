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

fn solve_program(robot_program: &String) -> Result<u64, Box<dyn std::error::Error>> {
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

fn rearrange_program(robot_program: String) -> Result<String, Box<dyn std::error::Error>> {
    let robot_pattern = "roygbv";
    let mut instr_order: Vec<char> = robot_pattern.chars().collect();
    instr_order[1..].reverse();

    // dbg!(&instr_order);
    // dbg!(&robot_program);

    let mut val_counts: HashMap<char, u64> = HashMap::new();
    for instruction in robot_program.chars().into_iter() {
        val_counts
            .entry(instruction)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }

    // dbg!(&val_counts);

    let mut rearragned_program = String::new();
    for instr in instr_order {
        if let Some(&count) = val_counts.get(&instr) {
            for _ in 0..count {
                rearragned_program.push(instr);
            }
        }
    }

    // dbg!(&rearragned_program);

    Ok(rearragned_program)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let file_path = args.input;

    let file =
        File::open(&file_path).map_err(|e| format!("Failed to open file {}: {}", file_path, e))?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let robot_program = line?;

        let lenght = solve_program(&robot_program)?;
        println!("Starting distance: {}", lenght);

        let rearranged_program = rearrange_program(robot_program)?;
        let lenght = solve_program(&rearranged_program)?;
        println!("Rearranged distance: {}", lenght);
    }

    Ok(())
}
