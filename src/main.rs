use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    path::PathBuf,
    process::exit,
    thread,
};

use clap::Parser;

use interval::{Interval, IntervalError};
use itertools::Itertools;
use regex::Regex;

#[derive(Parser)]
#[command(version, about, long_about=None)]
struct Cli {
    /// Prefix each line of output with the 1-based line number within its
    /// input file.
    #[arg(short, long, default_value_t = false)]
    line_number: bool,

    /// Print num lines of trailing context before matching lines.
    #[arg(short, long, default_value_t = 0, value_name = "num")]
    before_context: u8,

    /// Print num lines of trailing context after matching lines.
    #[arg(short, long, default_value_t = 0, value_name = "num")]
    after_context: u8,

    /// The regular expression to match.
    #[arg(required = true)]
    pattern: String,

    /// List of files to search.
    #[arg(required = true)]
    files: Vec<PathBuf>,
}

// Result from a thread
struct RustleSuccess {
    intervals: Vec<Interval<usize>>,
    lines: Vec<String>,
}

// Result from a failed thread
struct RustleFailure {
    error: String,
}

fn read_file(file: impl Read) -> Vec<String> {
    BufReader::new(file).lines().map_while(Result::ok).collect()
}

fn create_regex(pattern: String) -> Regex {
    match Regex::new(&pattern) {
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

fn find_matching_lines(lines: &[String], regex: &Regex) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| match regex.is_match(line) {
            true => Some(i),
            false => None,
        })
        .collect() // turns anything iterable into a collection
}

fn create_intervals(
    lines: Vec<usize>,
    before_context: usize,
    after_context: usize,
) -> Result<Vec<Interval<usize>>, IntervalError> {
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

fn merge_intervals(intervals: Vec<Interval<usize>>) -> Vec<Interval<usize>> {
    intervals
        .into_iter()
        .coalesce(|p, c| p.merge(&c).map_err(|_| (p, c)))
        .collect()
}

fn print_results(intervals: Vec<Interval<usize>>, lines: Vec<String>, line_number: bool) {
    for interval in intervals {
        for (line_no, line) in lines
            .iter()
            .enumerate()
            .take(interval.end + 1)
            .skip(interval.start)
        {
            if line_number {
                print!("{}: ", line_no + 1);
            }
            println!("{}", line);
        }
    }
}
fn main() {
    let cli = match Cli::try_parse_from([
        "rustle", // executable name
        "--line-number",
        "--before-context",
        "1",
        "--after-context",
        "1",
        "(all)|(will)", // pattern
        // file(s)...
        "poem.txt",
        "bad_file.txt", // intention failure
        "scoped_threads.txt",
    ]) {
        Ok(cli) => cli,
        Err(e) => {
            eprintln!("Error parsing command line arguments: {e:?}");
            exit(1);
        }
    };

    // get values from clap
    let pattern: String = cli.pattern;
    let line_number = cli.line_number;
    let before_context = cli.before_context as usize;
    let after_context = cli.after_context as usize;
    // let filename = "poem.txt";

    let regex = create_regex(pattern);

    let files = cli.files;

    thread::scope(|s| {
        let handles: Vec<_> = files
            .iter()
            .map(|file| {
                let filename = match file.to_str() {
                    Some(filename) => filename,
                    None => {
                        return Err(RustleFailure {
                            error: format!("Invalid filename: {}", file.display()),
                        });
                    }
                };

                if !file.exists() {
                    return Err(RustleFailure {
                        error: format!("File not found: {}", filename),
                    });
                }

                Ok(filename)
            })
            .map_ok(|filename| {
                let regex = regex.clone();
                // only spawn a thread for accessible file
                s.spawn(move || {
                    let lines = match File::open(filename) {
                        // filename borrowed
                        Ok(file) => read_file(file),
                        Err(e) => {
                            eprintln!("Error opening {filename}, {e}");
                            exit(1);
                        }
                    };
                    // let lines = read_file(mock_file);

                    // store the 0-based line number for any matched line
                    let match_lines = find_matching_lines(&lines, &regex);

                    // create intervals of the form [a,b] with the before/after
                    // context
                    let intervals =
                        match create_intervals(match_lines, before_context, after_context) {
                            Ok(intervals) => intervals,
                            Err(_) => {
                                return Err(RustleFailure {
                                    error: String::from(
                                        "An error occurred while creating intervals",
                                    ),
                                });
                            }
                        };

                    // merge overlapping intervals
                    let intervals = merge_intervals(intervals);
                    Ok(RustleSuccess { intervals, lines })
                })
            })
            .collect();

        // process all the results
        for handle in handles {
            let result = match handle {
                Ok(scoped_join_handle) => scoped_join_handle,
                Err(e) => {
                    eprintln!("{}", e.error);
                    continue;
                }
            };

            if let Ok(result) = result.join() {
                match result {
                    Ok(result) => print_results(result.intervals, result.lines, line_number),
                    Err(e) => eprintln!("{}", e.error),
                };
            };
        }
    });

    // let lines = match File::open(filename) {
    //     Ok(file) => read_file(file),
    //     Err(e) => {
    //         eprintln!("Error opening {filename}, {e}");
    //         exit(1);
    //     }
    // };

    // let match_lines = find_matching_lines(&lines, regex);

    // // creating the intervals
    // let intervals: Vec<_> = match create_intervals(match_lines, before_context, after_context) {
    //     Ok(intervals) => intervals,
    //     Err(_) => {
    //         eprintln!("An error occurred while creating intervals");
    //         exit(1);
    //     }
    // };

    // // merge overlapping intervals
    // let intervals = merge_intervals(intervals);

    // print_results(intervals, lines, line_number);
}
