use linecheck::Message;

/// The parts of a config error, as fields of the JSON result.
#[derive(serde::Serialize)]
pub(crate) struct ErrorParts {
    code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
    fix: String,
}

impl From<Message> for ErrorParts {
    fn from(m: Message) -> Self {
        Self {
            code: m.code,
            problem: m.problem,
            fix: m.fix,
        }
    }
}
