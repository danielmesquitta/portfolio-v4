//! Checks that a conversation has the shape the panel sends.

use std::fmt;

use crate::{MAX_ANSWER_CHARS, MAX_QUESTION_CHARS, MAX_TURNS, Role, Turn};

/// Why the Worker refuses a conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TurnsError {
    /// There is no message.
    Empty,
    /// There are more than [`MAX_TURNS`] messages.
    TooMany,
    /// The last message is not from the visitor, so there is no question.
    NoQuestion,
    /// The new question has more than [`MAX_QUESTION_CHARS`] characters. A
    /// visitor can cause this, so it gets a fixed answer, not an error.
    QuestionTooLong,
    /// An earlier message is longer than the panel can send.
    HistoryTooLong,
}

impl fmt::Display for TurnsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self {
            Self::Empty => "the conversation is empty",
            Self::TooMany => "the conversation has too many messages",
            Self::NoQuestion => "the last message is not a question from the visitor",
            Self::QuestionTooLong => "the question is too long",
            Self::HistoryTooLong => "an earlier message is too long",
        };
        f.write_str(reason)
    }
}

impl std::error::Error for TurnsError {}

/// Checks that a conversation has the shape the panel sends.
///
/// # Errors
///
/// Returns the first rule that `turns` breaks.
pub fn check_turns(turns: &[Turn]) -> Result<(), TurnsError> {
    let Some((question, history)) = turns.split_last() else {
        return Err(TurnsError::Empty);
    };
    if turns.len() > MAX_TURNS {
        return Err(TurnsError::TooMany);
    }
    if question.role != Role::Visitor {
        return Err(TurnsError::NoQuestion);
    }
    if question.text.chars().count() > MAX_QUESTION_CHARS {
        return Err(TurnsError::QuestionTooLong);
    }
    let too_long = |turn: &Turn| {
        let limit = match turn.role {
            Role::Visitor => MAX_QUESTION_CHARS,
            Role::Assistant => MAX_ANSWER_CHARS,
        };
        turn.text.chars().count() > limit
    };
    if history.iter().any(too_long) {
        return Err(TurnsError::HistoryTooLong);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(role: Role, text: &str) -> Turn {
        Turn {
            role,
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_conversation_that_ends_with_a_question_passes() {
        let turns = [
            turn(Role::Visitor, "Where does he work?"),
            turn(Role::Assistant, "At Reddit."),
            turn(Role::Visitor, "Since when?"),
        ];
        assert_eq!(check_turns(&turns), Ok(()));
    }

    #[test]
    fn a_conversation_without_a_question_fails() {
        assert_eq!(check_turns(&[]), Err(TurnsError::Empty));
        let answer_last = [
            turn(Role::Visitor, "Where does he work?"),
            turn(Role::Assistant, "At Reddit."),
        ];
        assert_eq!(check_turns(&answer_last), Err(TurnsError::NoQuestion));
    }

    #[test]
    fn the_sizes_have_limits() {
        let long_question = "a".repeat(MAX_QUESTION_CHARS + 1);
        assert_eq!(
            check_turns(&[turn(Role::Visitor, &long_question)]),
            Err(TurnsError::QuestionTooLong)
        );
        // Characters count, not bytes: "ã" is two bytes.
        let at_the_limit = "ã".repeat(MAX_QUESTION_CHARS);
        assert_eq!(check_turns(&[turn(Role::Visitor, &at_the_limit)]), Ok(()));

        let long_answer = "a".repeat(MAX_ANSWER_CHARS + 1);
        let forged = [
            turn(Role::Assistant, &long_answer),
            turn(Role::Visitor, "And then?"),
        ];
        assert_eq!(check_turns(&forged), Err(TurnsError::HistoryTooLong));

        let many: Vec<Turn> = (0..=MAX_TURNS).map(|_| turn(Role::Visitor, "Hi")).collect();
        assert_eq!(check_turns(&many), Err(TurnsError::TooMany));
        assert_eq!(check_turns(&many[1..]), Ok(()));
    }
}
