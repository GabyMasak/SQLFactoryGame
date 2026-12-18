use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Game {
    dialogue_index: usize,
}

#[wasm_bindgen]
impl Game {

    // Creates a new game
    #[wasm_bindgen(constructor)]
    pub fn new() -> Game {
        Game {
            dialogue_index: 0,
        }
    }

    // Returns the current dialogue
    pub fn current_dialogue(&self) -> String {
        let dialogues = [
            "Welcome, traveler.",
            "You've arrived in a world unlike any other.",
            "Your story is about to begin.",
            "But first, there's something you should know...",
            "Every journey begins with a single step.",
            "Unfortunately, this journey ends here. For now.",
        ];

        if self.dialogue_index < dialogues.len() {
            dialogues[self.dialogue_index].to_string()
        } else {
            "The End".to_string()
        }
    }

    // Advances the dialogue
    pub fn continue_dialogue(&mut self) {
        if !self.is_finished() {
            self.dialogue_index += 1;
        }
    }

    // Checks whether the game has ended
    pub fn is_finished(&self) -> bool {
        self.dialogue_index >= 6
    }
}