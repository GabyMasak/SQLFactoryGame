use wasm_bindgen::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Dialogue {
    speaker: String,
    text: String,

    #[serde(default)]
    name_prompt: bool,
}

#[wasm_bindgen]
pub struct Game {
    dialogue_index: usize,
    dialogues: Vec<Dialogue>,
    player_name: String,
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
            player_name: String::new(),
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

        let text = &self.dialogues[self.dialogue_index].text;

        text.replace("{player_name}", &self.player_name)
    }

    pub fn is_name_prompt(&self) -> bool {
        if self.is_finished() {
            return false;
        }

        self.dialogues[self.dialogue_index].name_prompt
    }

    pub fn set_player_name(&mut self, name: &str) -> bool {
        if !self.is_name_prompt() {
            return false;
        }

        let trimmed_name = name.trim();

        if trimmed_name.is_empty() || trimmed_name.chars().count() > 24 {
            return false;
        }

        self.player_name = trimmed_name.to_string();
        self.dialogue_index += 1;

        true
    }

    // Return the player's name to JavaScript
    pub fn player_name(&self) -> String {
        self.player_name.clone()
    }

    pub fn continue_dialogue(&mut self) {
        if !self.is_finished() && !self.is_name_prompt() {
            self.dialogue_index += 1;
        }
    }

    pub fn is_finished(&self) -> bool {
        self.dialogue_index >= self.dialogues.len()
    }
}