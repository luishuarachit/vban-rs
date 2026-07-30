//! Builder for composing VBAN TEXT command scripts.

/// Builder that chains multiple parameter assignments into a single VBAN script.
///
/// Scripts use `;` as the statement separator and are terminated with a final `;`.
///
/// # Example
///
/// ```
/// use vban_text::ScriptBuilder;
///
/// let script = ScriptBuilder::new()
///     .set("Strip[0].Mute", 1)
///     .set("Strip[0].Gain", -6.0)
///     .build();
///
/// assert_eq!(script, "Strip[0].Mute=1;Strip[0].Gain=-6;");
/// ```
pub struct ScriptBuilder {
    parts: Vec<String>,
}

impl ScriptBuilder {
    /// Create a new empty script builder.
    pub fn new() -> Self {
        Self { parts: Vec::new() }
    }

    /// Append a `param=value` assignment.
    pub fn set(mut self, param: &str, value: impl std::fmt::Display) -> Self {
        self.parts.push(format!("{}={}", param, value));
        self
    }

    /// Append a raw script fragment (no `=` formatting applied).
    pub fn set_raw(mut self, script: &str) -> Self {
        self.parts.push(script.to_string());
        self
    }

    /// Build the final script string with a trailing `;`.
    pub fn build(&self) -> String {
        if self.parts.is_empty() {
            return ";".to_string();
        }
        self.parts.join(";") + ";"
    }
}

impl Default for ScriptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_script() {
        let s = ScriptBuilder::new().build();
        assert_eq!(s, ";");
    }

    #[test]
    fn single_parameter() {
        let s = ScriptBuilder::new().set("Strip[0].Mute", 1).build();
        assert_eq!(s, "Strip[0].Mute=1;");
    }

    #[test]
    fn multiple_parameters() {
        let s = ScriptBuilder::new()
            .set("Strip[0].Mute", 1)
            .set("Strip[0].Gain", -6.0)
            .build();
        assert_eq!(s, "Strip[0].Mute=1;Strip[0].Gain=-6;");
    }

    #[test]
    fn raw_fragment() {
        let s = ScriptBuilder::new().set_raw("Strip[0].Mute=1").build();
        assert_eq!(s, "Strip[0].Mute=1;");
    }
}
