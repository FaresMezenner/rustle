use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    process::exit,
};

// use clap;
use regex::Regex;

fn read_file(file: impl Read) -> Vec<String> {
    BufReader::new(file).lines().map_while(Result::ok).collect()
}

fn create_regex(pattern: &str) -> Regex {
    match Regex::new(pattern) {
        Ok(regex) => {
            println!("{pattern} is a valid regular expression!");
            regex
        }
        Err(e) => {
            eprintln!("{e}");
            exit(1);
        }
    }
}

fn find_matching_lines(lines: &Vec<String>, regex: Regex) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| match regex.is_match(line) {
            true => Some(i),
            false => None,
        })
        .collect()
}

fn create_intervals(
    lines: Vec<usize>,
    before_context: usize,
    after_context: usize,
) -> Vec<(usize, usize)> {
    lines
        .iter()
        .map(|line| {
            (
                line.saturating_sub(before_context),
                line.saturating_add(after_context),
            )
        })
        .collect()
}

fn merge_intervals(intervals: &mut Vec<(usize, usize)>) {
    intervals.dedup_by(|next, prev| {
        if prev.1 < next.0 {
            false
        } else {
            prev.1 = next.1;
            true
        }
    });
}

fn print_results(intervals: Vec<(usize, usize)>, lines: Vec<String>) {
    for (start, end) in intervals {
        for (line_no, line) in lines.iter().enumerate().take(end + 1).skip(start) {
            println!("{}: {line}", line_no + 1)
        }
    }
}

fn main() {
    let filename = "poem.txt";

    let pattern = "him";
    let before_context = 1;
    let after_context = 1;

    let regext = create_regex(pattern);

    let lines = match File::open(filename) {
        Ok(file) => read_file(file),
        Err(e) => {
            eprintln!("Error opening {filename}, {e}");
            exit(1);
        }
    };

    let match_lines = find_matching_lines(&lines, regext);

    // creating the intervals
    let mut intervals: Vec<_> = create_intervals(match_lines, before_context, after_context);

    // merge overlapping intervals
    merge_intervals(&mut intervals);

    print_results(intervals, lines);
}
