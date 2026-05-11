use std::error::Error;

use wordle_bot::hueristic::WordleHeuristic;

fn main() -> Result<(), Box<dyn Error>> {
    let hueristic = WordleHeuristic::new("./assets/possible-answers.txt")?;

    hueristic.print_statistics();
    Ok(())
}
