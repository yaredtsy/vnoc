//! The settings, as the preset `balanced` answers them (`docs/29-tasks/build/03-phase-1-files-and-commands.md`, the top of phase 1; `model/05` §4).
//!
//! A stub: in phase 1 nothing asks the settings table, and every step that would is written to ask [`answer`] and nothing else, so that no step
//! has to be opened again when TK12 fills this file (families, presets, the walk down the tasks). Until then the answer is what `balanced` says.

/// A key of `[tasks]` that a step asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// `why-min-words`: how many words a write's why must keep after the role's words and the node's name are dropped (`model/01` §3)
    WhyMinWords,
    /// `rule-tag`: the tag that makes a note on a node a rule for whoever writes there (`model/09` §3)
    RuleTag,
}

/// What a setting is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Number(usize),
    Word(&'static str),
}

impl Value {
    /// The number; a word is `0`.
    pub fn number(self) -> usize {
        match self {
            Value::Number(n) => n,
            Value::Word(_) => 0,
        }
    }

    /// The word; a number is `""`.
    pub fn word(self) -> &'static str {
        match self {
            Value::Word(w) => w,
            Value::Number(_) => "",
        }
    }
}

/// What the preset `balanced` says of one setting.
pub fn answer(setting: Setting) -> Value {
    match setting {
        Setting::WhyMinWords => Value::Number(3),
        Setting::RuleTag => Value::Word("rule"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_says_three_words_and_the_tag_rule() {
        assert_eq!(answer(Setting::WhyMinWords).number(), 3);
        assert_eq!(answer(Setting::RuleTag).word(), "rule");
    }
}
