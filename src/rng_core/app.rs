use rand::Rng;

/// Which input field is currently active
#[derive(PartialEq, Clone, Copy)]
pub enum InputField {
    Lower,
    Upper,
}

/// The main application state
pub struct App {
    pub lower_input: String,
    pub upper_input: String,
    pub active_field: InputField,
    pub result: Option<i64>,
    pub error: Option<String>,
}

impl App {
    pub fn new() -> Self {
        Self {
            lower_input: String::from("1"),
            upper_input: String::from("100"),
            active_field: InputField::Lower,
            result: None,
            error: None,
        }
    }

    fn reset_error_and_result(&mut self) {
        self.error = None;
        self.result = None;
    }

    /// Parse inputs and generate a random number in the range
    pub fn generate(&mut self) {
        // reset internal state
        self.reset_error_and_result();

        // validate bounds
        let Ok(lower) = self.lower_input.parse::<i64>() else {
            self.error = Some("Invalid lower bound".into());
            return;
        };

        let Ok(upper) = self.upper_input.parse::<i64>() else {
            self.error = Some("Invalid upper bound".into());
            return;
        };

        if lower > upper {
            self.error = Some("Lower must be ≤ upper".into());
            return;
        }

        let mut rng = rand::rng();
        self.result = Some(rng.random_range(lower..=upper));
    }

    /// Switch between Lower and Upper input fields
    pub fn toggle_field(&mut self) {
        self.active_field = match self.active_field {
            InputField::Lower => InputField::Upper,
            InputField::Upper => InputField::Lower,
        };
    }

    /// Get a mutable reference to the currently active input
    pub fn current_input(&mut self) -> &mut String {
        match self.active_field {
            InputField::Lower => &mut self.lower_input,
            InputField::Upper => &mut self.upper_input,
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
