//! The settings, as the preset `balanced` answers them (`docs/29-tasks/build/03-phase-1-files-and-commands.md`, the top of phase 1; `model/05` §4).
//!
//! A stub: in phase 1 nothing asks the settings table, and every step that would is written to ask [`answer`] and nothing else, so that no step
//! has to be opened again when TK12 fills this file (families, presets, the walk down the tasks). Until then the answer is what `balanced` says.

/// A key of `[tasks]` that a step asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// `description-min-words`: how many words a leaf's own description must keep after the role's words and the node's name are dropped (`model/01` §3)
    DescriptionMinWords,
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
        Setting::DescriptionMinWords => Value::Number(3),
        Setting::RuleTag => Value::Word("rule"),
    }
}

/// The names of the situations this phase asks about (`model/05` §2): each is a row of the table in TK12, and one answer here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Name {
    /// a `creates` with the name of something else (`plan-check`)
    Similar,
    /// a `with` ripple of more than three nodes (`plan-check`)
    WideRipple,
    /// a ripple node that never names its leaf's node (`plan-check`)
    Untied,
    /// a `removes` on a node that something still names (`plan-check`)
    StillUsed,
    /// a planned node gets another name or place (`plan-change`)
    Renamed,
    /// a plan or a split **you** wrote (`your-plan`)
    YourPlan,
}

/// What a row says: who answers, or what happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// only you
    You,
    /// the agent proposes, and your click makes it so
    Confirm,
    /// the agent answers, with a why, in its plan
    Agent,
    /// said, and nothing more
    Show,
    /// not asked: the plan is approved as written (`your-plan`)
    Off,
}

/// What `balanced` says of a situation's name: the family's answer (`model/05` §2). One function, which TK12's table replaces.
pub fn who(name: Name) -> Who {
    match name {
        Name::Similar | Name::WideRipple | Name::Untied | Name::StillUsed => Who::Agent,
        Name::Renamed => Who::Confirm,
        Name::YourPlan => Who::Off,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_has_the_agent_answer_the_checks_of_a_plan_and_a_plan_by_you_is_approved() {
        for name in [
            Name::Similar,
            Name::WideRipple,
            Name::Untied,
            Name::StillUsed,
        ] {
            assert_eq!(who(name), Who::Agent);
        }
        assert_eq!(who(Name::Renamed), Who::Confirm);
        assert_eq!(who(Name::YourPlan), Who::Off);
    }

    #[test]
    fn balanced_says_three_words_and_the_tag_rule() {
        assert_eq!(answer(Setting::DescriptionMinWords).number(), 3);
        assert_eq!(answer(Setting::RuleTag).word(), "rule");
    }
}
