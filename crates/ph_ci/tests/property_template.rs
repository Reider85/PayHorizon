use proptest::prelude::*;

use ph_ci::{missing_required_lines, REQUIRED_JOB_LINES};

proptest! {
    #[test]
    fn indentation_does_not_hide_required_job_lines(
        padding in prop::string::string_regex("[ \t]{0,4}").unwrap()
    ) {
        let workflow = REQUIRED_JOB_LINES
            .iter()
            .map(|line| format!("{padding}- run: {line}\n"))
            .collect::<String>();
        prop_assert!(missing_required_lines(&workflow).is_empty());
    }
}
