use wasm_bindgen::prelude::*;

// The opening dialogue for our game
const DIALOGUES: [&str; 8] = [
    "Plant Manager: Ah! You must be our new temp! WELCOME TO SQL FACTORY! You're late. Just kidding. You're early. I don't actually own a clock.",

    "Plant Manager: I'm the Plant Manager. Glad you could make it on such short notice.",

    "Plant Manager: Our Computer called in sick this morning. Something about a virus. HR says computers are entitled to sick leave now. Don't ask.",

    "Plant Manager: Anyway, we can't shut down production just because a computer needs a sick day!",

    "Plant Manager: That's where you come in. We need someone to keep this factory running. You do know what SQL is, right?",

    "Plant Manager: Don't worry, we'll start you off with something simple.",

    "Plant Manager: Your job will be to help us retrieve and organize the information we need.",

    "Plant Manager: Ready? Great! Let's get to work!",
];

#[wasm_bindgen]
pub struct Game {
    dialogue_index: usize,
}

#[wasm_bindgen]
impl Game {

    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        Game {
            dialogue_index: 0,
        }
    }

    pub fn current_dialogue(&self) -> String {
        if self.is_finished() {
            return "End of Introduction".to_string();
        }

        DIALOGUES[self.dialogue_index].to_string()
    }

    pub fn continue_dialogue(&mut self) {
        if !self.is_finished() {
            self.dialogue_index += 1;
        }
    }

    pub fn is_finished(&self) -> bool {
        self.dialogue_index >= DIALOGUES.len()
    }
}