use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    process::exit,
};

// use clap;
use itertools::Itertools;
use regex::Regex;

struct Interval {
    start: usize,
    end: usize,
}

impl Interval {
    fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    fn overlaps(&self, other: &Interval) -> bool {
        self.end >= other.start
    }

    fn merge(&self, other: &Interval) -> Self {
        Interval::new(self.start, other.end)
    }
}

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
) -> Vec<Interval> {
    lines
        .iter()
        .map(|line| {
            Interval::new(
                line.saturating_sub(before_context),
                line.saturating_add(after_context),
            )
        })
        .collect()
}

fn merge_intervals(intervals: Vec<Interval>) -> Vec<Interval> {
    intervals
        .into_iter()
        .coalesce(|p, c| match p.overlaps(&c) {
            true => Ok(p.merge(&c)),
            false => Err((p, c)),
        })
        .collect()
}

fn print_results(intervals: Vec<Interval>, lines: Vec<String>) {
    for interval in intervals {
        for (line_no, line) in lines
            .iter()
            .enumerate()
            .take(interval.end + 1)
            .skip(interval.start)
        {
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
    let intervals: Vec<_> = create_intervals(match_lines, before_context, after_context);

    // merge overlapping intervals
    let intervals = merge_intervals(intervals);

    print_results(intervals, lines);
}
