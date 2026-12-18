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

    dcl_action: Option<String>,
    dcl_privilege: Option<String>,
    dcl_table: Option<String>,
    dcl_user: Option<String>,
    dcl_passed: bool,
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
            dcl_action: None,
            dcl_privilege: None,
            dcl_table: None,
            dcl_user: None,
            dcl_passed: false,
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

    // Reset the DCL exercise.
    pub fn dcl_reset(&mut self) {
        self.dcl_action = None;
        self.dcl_privilege = None;
        self.dcl_table = None;
        self.dcl_user = None;
        self.dcl_passed = false;
    }


    // Determine the current selection step.
    pub fn dcl_step(&self) -> usize {
        if self.dcl_action.is_none() {
            return 0;
        }
        if self.dcl_privilege.is_none() {
            return 1;
        }
        if self.dcl_table.is_none() {
            return 2;
        }
        if self.dcl_user.is_none() {
            return 3;
        }
        4
    }


    // Select GRANT.
    pub fn dcl_select_action(&mut self, action: &str) {
        if self.dcl_passed || self.dcl_step() != 0 {
            return;
        }
        if action == "GRANT" {
            self.dcl_action = Some(action.to_string());
        }
    }

    // Select a SQL privilege.
    pub fn dcl_select_privilege(&mut self, privilege: &str) {
        if self.dcl_passed || self.dcl_step() != 1 {
            return;
        }
        let valid_privileges = [
            "ALL PRIVILEGES",
            "SELECT",
            "INSERT",
            "UPDATE",
            "DELETE",
        ];
        if valid_privileges.contains(&privilege) {
            self.dcl_privilege = Some(privilege.to_string());
        }
    }

    // Select a database table.
    pub fn dcl_select_table(&mut self, table: &str) {
        if self.dcl_passed || self.dcl_step() != 2 {
            return;
        }

        let valid_tables = [
            "production_orders",
            "inventory",
            "payroll",
        ];

        if valid_tables.contains(&table) {
            self.dcl_table = Some(table.to_string());
        }
    }


    // Select an employee.
    pub fn dcl_select_user(&mut self, user: &str) {
        if self.dcl_passed || self.dcl_step() != 3 {
            return;
        }

        let valid_users = [
            self.player_name.as_str(),
            "Sam",
            "Alex",
        ];

        if valid_users.contains(&user) {
            self.dcl_user = Some(user.to_string());
        }
    }


    // Undo the most recent selection.
    pub fn dcl_undo(&mut self) {
        if self.dcl_passed {
            return;
        }
        if self.dcl_user.is_some() {
            self.dcl_user = None;
        } else if self.dcl_table.is_some() {
            self.dcl_table = None;
        } else if self.dcl_privilege.is_some() {
            self.dcl_privilege = None;
        } else {
            self.dcl_action = None;
        }
    }


    // Generate the SQL preview.

    pub fn dcl_sql(&self) -> String {
        let Some(action) = &self.dcl_action else {
            return (
                "GRANT privileges ON TABLE object_name TO 'user';\n"
            ).to_string()
                + "REVOKE privileges ON TABLE object_name FROM 'user';";
        };

        let privilege = self.dcl_privilege
            .as_deref()
            .unwrap_or("privileges");

        let table = self.dcl_table
            .as_deref()
            .unwrap_or("object_name");

        let user = match self.dcl_user.as_deref() {
            Some(name) => format!(
                "'{}'",
                name.replace('\'', "''")
            ),
            None => "'user'".to_string(),
        };

        let direction = if action == "GRANT" {
            "TO"
        } else {
            "FROM"
        };

        format!(
            "{} {} ON TABLE {} {} {};",
            action,
            privilege,
            table,
            direction,
            user
        )
    }


    // Validate the player's answer.
    pub fn dcl_submit(&mut self) -> bool {
        if self.dcl_passed || self.dcl_step() != 4 {
            return false;
        }
        let correct =
            self.dcl_action.as_deref() == Some("GRANT")
                && self.dcl_privilege.as_deref() == Some("ALL PRIVILEGES")
                && self.dcl_table.as_deref() == Some("production_orders")
                && self.dcl_user.as_deref() == Some(self.player_name.as_str());
        if correct {
            self.dcl_passed = true;
        }
        correct
    }


    // Return completion status.
    pub fn dcl_has_passed(&self) -> bool {
        self.dcl_passed
    }
}