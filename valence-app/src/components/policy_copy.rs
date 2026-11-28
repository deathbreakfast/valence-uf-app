//! Plain-language wording for Valence privacy policy names.

/// Who a read policy lets through, as the start of a sentence ("Only the owner").
#[must_use]
pub fn policy_audience(policy: &str) -> String {
    let p = policy.to_ascii_lowercase();
    if let Some(edge) = p.strip_prefix("defer_to_edge:") {
        return format!("Only readers of the linked {edge}");
    }
    let audience = match p.as_str() {
        "system_only" => "Only the system",
        "authenticated" | "allow_signed_in" => "Anyone signed in",
        "public_read" | "allow_all" => "Anyone",
        "block_all" | "deny_all" => "No one",
        _ if p.contains("owner") => "Only the owner",
        _ => "Only readers its policy allows",
    };
    audience.to_string()
}

/// "<who> can read it (<policy>)." for a hidden field.
#[must_use]
pub fn hidden_field_reason(policy: &str) -> String {
    format!("{} can read it ({policy}).", policy_audience(policy))
}

/// Clause for "Its read policy, <policy>, <clause>, …" on a record the viewer can't read.
#[must_use]
pub fn read_denial_clause(policy: &str) -> String {
    let p = policy.to_ascii_lowercase();
    match p.as_str() {
        "block_all" | "deny_all" => "blocks every reader".to_string(),
        "system_only" => "lets only the system read it".to_string(),
        "authenticated" | "allow_signed_in" => "lets only signed-in members read it".to_string(),
        _ if p.contains("owner") => "lets only its owner read it".to_string(),
        _ if p.starts_with("defer_to_edge:") => {
            format!(
                "lets only {} read it",
                policy_audience(policy).to_lowercase()
            )
        }
        _ => "doesn't let you read it".to_string(),
    }
}

/// What a policy allows for `action` (`read`, `update`, …) when it carries no
/// description of its own.
#[must_use]
pub fn policy_allows(policy: &str, action: &str) -> String {
    let verb = match action {
        "read" => "read",
        "create" => "create",
        "update" => "change",
        "delete" => "delete",
        other => other,
    };
    let who = policy_audience(policy);
    if who == "No one" {
        format!("No one can {verb} them.")
    } else if who == "Only readers its policy allows" {
        format!("Callers this rule accepts can {verb} them.")
    } else {
        let who = who.strip_prefix("Only ").unwrap_or(&who);
        let who = format!("{}{}", who[..1].to_uppercase(), &who[1..]);
        format!("{who} can {verb} them.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_policies_name_the_owner() {
        assert_eq!(
            hidden_field_reason("allow_owner"),
            "Only the owner can read it (allow_owner)."
        );
        assert_eq!(
            hidden_field_reason("owner_by_id"),
            "Only the owner can read it (owner_by_id)."
        );
        assert_eq!(
            read_denial_clause("owner_by_user_field"),
            "lets only its owner read it"
        );
    }

    #[test]
    fn common_policies_have_audiences() {
        assert_eq!(policy_audience("system_only"), "Only the system");
        assert_eq!(policy_audience("authenticated"), "Anyone signed in");
        assert_eq!(policy_audience("block_all"), "No one");
        assert_eq!(
            policy_audience("defer_to_edge:todo"),
            "Only readers of the linked todo"
        );
    }

    #[test]
    fn unknown_policy_falls_back_sad() {
        assert_eq!(
            policy_audience("custom_rule"),
            "Only readers its policy allows"
        );
        assert_eq!(read_denial_clause("custom_rule"), "doesn't let you read it");
        assert_eq!(
            policy_allows("custom_rule", "read"),
            "Callers this rule accepts can read them."
        );
    }

    #[test]
    fn policy_allows_reads_like_a_sentence() {
        assert_eq!(
            policy_allows("allow_owner", "update"),
            "The owner can change them."
        );
        assert_eq!(
            policy_allows("authenticated", "read"),
            "Anyone signed in can read them."
        );
        assert_eq!(
            policy_allows("block_all", "delete"),
            "No one can delete them."
        );
    }
}
