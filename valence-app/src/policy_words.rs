//! Plain-words descriptions of Valence privacy policy names for the record, schema and
//! trait pages.

/// Who a policy lets through, guessed from the rule's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Audience {
    Owner,
    SignedIn,
    Anyone,
    System,
    NoOne,
    Parent,
    Other,
}

fn audience(policy: &str) -> Audience {
    let p = policy.to_ascii_lowercase();
    if p.starts_with("defer_to_edge") {
        Audience::Parent
    } else if p.contains("owner") {
        Audience::Owner
    } else if p == "authenticated" || p.contains("signed_in") || p == "deny_anonymous" {
        Audience::SignedIn
    } else if p.contains("public") {
        Audience::Anyone
    } else if p.contains("system") {
        Audience::System
    } else if p == "default_deny" || p == "block_all" {
        Audience::NoOne
    } else {
        Audience::Other
    }
}

/// Who can read a field its policy hides: "Only the owner", "No one", …
#[must_use]
pub(crate) fn who_can_read(policy: &str) -> &'static str {
    match audience(policy) {
        Audience::Owner => "Only the owner",
        Audience::SignedIn => "Anyone signed in",
        Audience::Anyone => "Anyone",
        Audience::System => "Only the system",
        Audience::NoOne => "No one",
        Audience::Parent => "Whoever can read the parent record",
        Audience::Other => "Only people this policy allows",
    }
}

/// The hidden-record sentence: "This todo exists. Its read policy, owner_by_user_field, lets
/// only its owner read it, and ValenceAdmin doesn't change that. …"
#[must_use]
pub(crate) fn hidden_record_sentence(schema: &str, policy: &str) -> String {
    let clause = match audience(policy) {
        Audience::Owner => "lets only its owner read it",
        Audience::SignedIn => "lets anyone signed in read it",
        Audience::Anyone => "lets anyone read it",
        Audience::System => "lets only the system read it",
        Audience::NoOne => "lets no one read it",
        Audience::Parent => "follows the read policy of the record it belongs to",
        Audience::Other => "doesn't include you",
    };
    format!(
        "This {schema} exists. Its read policy, {policy}, {clause}, and ValenceAdmin doesn't \
         change that. Its owner, created time and deletion history are still shown below."
    )
}

/// What a trait policy rule allows, for the trait page's Policies it adds card.
#[must_use]
pub(crate) fn policy_allows(action: &str, bucket: &str, policy: &str) -> String {
    let blocks = bucket.contains("block");
    let who = audience(policy);
    if who == Audience::Owner && !blocks {
        return match action {
            "read" => "The owner can read records that carry this trait.".to_string(),
            "create" => "The owner can create them.".to_string(),
            "update" => "The owner can change them.".to_string(),
            "delete" => "The owner can delete them.".to_string(),
            other => format!("The owner can {other} them."),
        };
    }
    let verb = match action {
        "read" => "read",
        "create" => "create",
        "update" => "change",
        "delete" => "delete",
        other => other,
    };
    let subject = match who {
        Audience::Owner => "the owner",
        Audience::SignedIn => "anyone signed in",
        Audience::Anyone => "anyone",
        Audience::System => "the system",
        Audience::NoOne => "everyone",
        Audience::Parent => "whoever can use the parent record",
        Audience::Other => "people this policy matches",
    };
    if blocks {
        format!("Stops {subject} from being able to {verb} them.")
    } else {
        format!("Lets {subject} {verb} them.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_policies_read_as_the_owner() {
        assert_eq!(who_can_read("owner_by_user_field"), "Only the owner");
        assert_eq!(who_can_read("allow_owner"), "Only the owner");
        assert!(hidden_record_sentence("todo", "allow_owner").starts_with(
            "This todo exists. Its read policy, allow_owner, lets only its owner read it"
        ));
        assert_eq!(
            policy_allows("read", "allow", "allow_owner"),
            "The owner can read records that carry this trait."
        );
        assert_eq!(
            policy_allows("update", "allow", "owner_by_id"),
            "The owner can change them."
        );
    }

    #[test]
    fn other_policies_have_words() {
        assert_eq!(who_can_read("authenticated"), "Anyone signed in");
        assert_eq!(who_can_read("default_deny"), "No one");
        assert_eq!(
            who_can_read("defer_to_edge:todo"),
            "Whoever can read the parent record"
        );
        assert_eq!(
            who_can_read("custom_rule"),
            "Only people this policy allows"
        );
        assert_eq!(
            policy_allows("read", "allow", "authenticated"),
            "Lets anyone signed in read them."
        );
        assert_eq!(
            policy_allows("delete", "always_block", "system_only"),
            "Stops the system from being able to delete them."
        );
    }
}
