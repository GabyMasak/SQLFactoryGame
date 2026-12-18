use wasm_bindgen::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Dialogue {
    speaker: String,
    text: String,
}

#[wasm_bindgen]
pub struct Game {
    dialogue_index: usize,
    dialogues: Vec<Dialogue>,
}

#[wasm_bindgen]
impl Game {

    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {

        let json_data = include_str!("dialogue.json");

        let dialogues: Vec<Dialogue> =
            serde_json::from_str(json_data)
                .expect("Invalid dialogue JSON");

        Game {
            dialogue_index: 0,
            dialogues,
        }
    }

    pub fn current_speaker(&self) -> String {

        if self.is_finished() {
            return String::new();
        }

        self.dialogues[self.dialogue_index]
            .speaker
            .clone()
    }

    pub fn current_dialogue(&self) -> String {

        if self.is_finished() {
            return "End of Introduction".to_string();
        }

        self.dialogues[self.dialogue_index]
            .text
            .clone()
    }

    pub fn continue_dialogue(&mut self) {

        if !self.is_finished() {
            self.dialogue_index += 1;
        }
    }

    pub fn is_finished(&self) -> bool {
        self.dialogue_index >= self.dialogues.len()
    }
}