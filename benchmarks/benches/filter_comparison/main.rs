use std::error::Error;
use std::hint::black_box;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cases::Case;
use tree::Tree;

mod cases;
mod tree;
#[path = "../workloads/mod.rs"]
mod workloads;

const RUNS_PER_SIDE: usize = 11;
const BATCH_SIZE: u32 = 32;
const BATCH_COUNT: u32 = 512;
const WARMUP_BATCHES: u32 = 64;

#[derive(Clone, Copy)]
enum Side {
    Scimera,
    ScimV2,
}

impl Side {
    const fn name(self) -> &'static str {
        match self {
            Self::Scimera => "scimera",
            Self::ScimV2 => "scim_v2",
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut smoke = false;
    let mut side = None;
    for argument in std::env::args().skip(1) {
        match argument.as_str() {
            "--bench" => {}
            "--smoke" => smoke = true,
            "--side=scimera" => side = Some(Side::Scimera),
            "--side=scim_v2" => side = Some(Side::ScimV2),
            _ => return Err(format!("unknown benchmark argument: {argument}").into()),
        }
    }

    let cases = cases::timed();
    let batch_count = if smoke { 1 } else { BATCH_COUNT };
    match side {
        Some(Side::Scimera) => measure(&cases, batch_count, str::parse::<scimera::v2::Filter>),
        Some(Side::ScimV2) => measure(&cases, batch_count, str::parse::<scim_v2::filter::Filter>),
        None => compare(&cases, smoke),
    }
}

fn compare(cases: &[Case], smoke: bool) -> Result<(), Box<dyn Error>> {
    verify_cases(cases)?;
    report_differences()?;

    let runs = if smoke { 1 } else { RUNS_PER_SIDE };
    let mut scimera_runs = Vec::with_capacity(runs);
    let mut scim_v2_runs = Vec::with_capacity(runs);
    for _ in 0..runs {
        scimera_runs.push(run_side(Side::Scimera, cases.len(), smoke)?);
        scim_v2_runs.push(run_side(Side::ScimV2, cases.len(), smoke)?);
    }

    let batch_count = if smoke { 1 } else { BATCH_COUNT };
    println!("\nMedian [min, max] ns per parse. {runs} alternating processes per side.");
    println!(
        "{} parses per process and input, except one for first_parse.\n",
        batch_count * BATCH_SIZE
    );
    println!("| input | bytes | expected | scimera | scim_v2 | scim_v2 / scimera | result |");
    println!("|---|---:|---|---:|---:|---:|---|");
    let first_parse = ("first_parse", &cases[0]);
    let rows = std::iter::once(first_parse).chain(cases.iter().map(|case| (case.name, case)));
    for (column, (name, case)) in rows.enumerate() {
        let scimera = Summary::new(scimera_runs.iter().map(|run| run[column]).collect());
        let scim_v2 = Summary::new(scim_v2_runs.iter().map(|run| run[column]).collect());
        let result = if smoke {
            "not measured"
        } else if scimera.max < scim_v2.min {
            "scimera faster"
        } else if scim_v2.max < scimera.min {
            "scim_v2 faster"
        } else {
            "inconclusive"
        };
        println!(
            "| {name} | {} | {} | {scimera} | {scim_v2} | {:.2} | {result} |",
            case.input.len(),
            if case.expected.is_some() {
                "accept"
            } else {
                "reject"
            },
            scim_v2.median / scimera.median,
        );
    }
    Ok(())
}

fn verify_cases(cases: &[Case]) -> Result<(), Box<dyn Error>> {
    for case in cases {
        for (side, actual) in parse_both(&case.input) {
            if actual != case.expected {
                return Err(format!(
                    "{} {}: expected {:?}, got {actual:?}",
                    side.name(),
                    case.name,
                    case.expected
                )
                .into());
            }
        }
    }
    println!("Verified {} timed inputs on both sides.\n", cases.len());
    Ok(())
}

fn report_differences() -> Result<(), Box<dyn Error>> {
    println!("Valid RFC 7644 syntax that at least one parser rejects. Not timed.\n");
    println!("| input | bytes | scimera | scim_v2 |");
    println!("|---|---:|---|---|");
    for difference in cases::differences() {
        let accepts = [difference.scimera_accepts, difference.scim_v2_accepts];
        for ((side, actual), accepts) in parse_both(&difference.input).into_iter().zip(accepts) {
            if actual.as_ref() != accepts.then_some(&difference.expected) {
                return Err(format!(
                    "{} {}: expected acceptance {accepts}, got {actual:?}",
                    side.name(),
                    difference.name
                )
                .into());
            }
        }
        let [scimera, scim_v2] = accepts.map(|accepts| if accepts { "accept" } else { "reject" });
        println!(
            "| {} | {} | {scimera} | {scim_v2} |",
            difference.name,
            difference.input.len()
        );
    }
    Ok(())
}

fn parse_both(input: &str) -> [(Side, Option<Tree>); 2] {
    let scimera = input.parse::<scimera::v2::Filter>();
    let scim_v2 = input.parse::<scim_v2::filter::Filter>();
    [
        (Side::Scimera, scimera.ok().as_ref().map(Tree::from)),
        (Side::ScimV2, scim_v2.ok().as_ref().map(Tree::from)),
    ]
}

fn run_side(side: Side, case_count: usize, smoke: bool) -> Result<Vec<f64>, Box<dyn Error>> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg(format!("--side={}", side.name()));
    if smoke {
        command.arg("--smoke");
    }
    let output = command.stderr(Stdio::inherit()).output()?;
    if !output.status.success() {
        return Err(format!("{} run failed: {}", side.name(), output.status).into());
    }
    let timings = String::from_utf8(output.stdout)?
        .lines()
        .map(str::parse)
        .collect::<Result<Vec<f64>, _>>()?;
    if timings.len() != case_count + 1 {
        return Err(format!("{} run printed {} timings", side.name(), timings.len()).into());
    }
    Ok(timings)
}

fn measure<Filter, ParseError>(
    cases: &[Case],
    batch_count: u32,
    parse: impl Fn(&str) -> Result<Filter, ParseError>,
) -> Result<(), Box<dyn Error>> {
    let start = Instant::now();
    let first = black_box(parse(black_box(&cases[0].input)));
    let first_elapsed = start.elapsed();
    if first.is_ok() != cases[0].expected.is_some() {
        return Err("first_parse: unexpected outcome".into());
    }
    drop(first);
    println!("{}", first_elapsed.as_nanos());

    let mut outputs = Vec::with_capacity(BATCH_SIZE as usize);
    for case in cases {
        let mut elapsed = Duration::ZERO;
        for batch in 0..WARMUP_BATCHES + batch_count {
            let start = Instant::now();
            for _ in 0..BATCH_SIZE {
                outputs.push(black_box(parse(black_box(&case.input))));
            }
            let duration = start.elapsed();
            if batch >= WARMUP_BATCHES {
                elapsed += duration;
            }
            let unexpected = outputs
                .drain(..)
                .filter(|output| output.is_ok() != case.expected.is_some())
                .count();
            if unexpected > 0 {
                return Err(format!("{}: {unexpected} unexpected outcomes", case.name).into());
            }
        }
        let operations = f64::from(batch_count * BATCH_SIZE);
        println!("{}", elapsed.as_secs_f64() * 1e9 / operations);
    }
    Ok(())
}

struct Summary {
    median: f64,
    min: f64,
    max: f64,
}

impl Summary {
    fn new(mut samples: Vec<f64>) -> Self {
        samples.sort_by(f64::total_cmp);
        Self {
            median: samples[samples.len() / 2],
            min: samples[0],
            max: samples[samples.len() - 1],
        }
    }
}

impl std::fmt::Display for Summary {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{:.0} [{:.0}, {:.0}]",
            self.median, self.min, self.max
        )
    }
}
