use std::{collections::HashMap, error::Error, fs};

pub struct WordleHeuristic<'a> {
    words: Vec<&'a str>,
    answer_frequencies: HashMap<char, LetterFrequency>,
}

#[derive(Default)]
struct LetterFrequency {
    pub total: f32,
    pub num_in_first_pos: f32,
    pub num_in_second_pos: f32,
    pub num_in_third_pos: f32,
    pub num_in_fourth_pos: f32,
    pub num_in_fifth_pos: f32,
}

impl<'a> WordleHeuristic<'a> {
    pub fn new(answers_path: &'static str) -> Result<Self, Box<dyn Error>> {
        let binding = fs::read_to_string(answers_path)?;
        let answers: Vec<_> = binding.lines().collect();
        let num_answer_characters = answers.len() * 5;

        let mut answer_frequencies: HashMap<char, LetterFrequency> = HashMap::default();

        for word in answers.iter() {
            for (i, character) in word.chars().enumerate() {
                answer_frequencies
                    .entry(character)
                    .and_modify(|frequency| {
                        frequency.total += 1.0;
                        match i {
                            0 => frequency.num_in_first_pos += 1.0,
                            1 => frequency.num_in_second_pos += 1.0,
                            2 => frequency.num_in_third_pos += 1.0,
                            3 => frequency.num_in_fourth_pos += 1.0,
                            _ => frequency.num_in_fifth_pos += 1.0,
                        };
                    })
                    .or_default();
            }
        }

        for (_, frequency) in answer_frequencies.iter_mut() {
            frequency.num_in_first_pos /= frequency.total;
            frequency.num_in_second_pos /= frequency.total;
            frequency.num_in_third_pos /= frequency.total;
            frequency.num_in_fourth_pos /= frequency.total;
            frequency.num_in_fifth_pos /= frequency.total;
            frequency.total /= num_answer_characters as f32;
        }

        Ok(WordleHeuristic {
            answer_frequencies,
        })
    }

    pub fn sort_list(&self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    pub fn print_statistics(&self) {
        println!(" \t    T \t\t    1 \t\t    2 \t\t    3 \t\t    4 \t\t    5");
        for (character, frequency) in self.answer_frequencies.iter() {
            println!(
                "{character}\t {:0<5.4} \t {:0<5.4} \t {:0<5.4} \t {:0<5.4} \t {:0<5.4} \t {:0<5.4}",
                frequency.total,
                frequency.num_in_first_pos,
                frequency.num_in_second_pos,
                frequency.num_in_third_pos,
                frequency.num_in_fourth_pos,
                frequency.num_in_fifth_pos
            );
        }
    }

}
