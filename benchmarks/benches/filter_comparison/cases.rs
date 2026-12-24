use crate::tree::Tree;
use crate::workloads::{COMPOUND_FILTER, USERNAME_LOOKUP};

const SCIMERA_MAX_CHAIN: usize = 32;
const SCIM_V2_MAX_TERMS: usize = 1024;

pub struct Case {
    pub name: &'static str,
    pub input: String,
    /// `None` when both parsers must reject the input.
    pub expected: Option<Tree>,
}

/// Syntax that RFC 7644 allows and at least one parser rejects.
pub struct Difference {
    pub name: &'static str,
    pub input: String,
    pub expected: Tree,
    pub scimera_accepts: bool,
    pub scim_v2_accepts: bool,
}

pub fn timed() -> Vec<Case> {
    let long_literal = "a".repeat(4096);
    vec![
        valid(
            "lookup",
            USERNAME_LOOKUP,
            compare("userName", "eq", r#""ada@example.com""#),
        ),
        valid(
            "compound",
            COMPOUND_FILTER,
            Tree::And(vec![
                compare("active", "eq", "true"),
                value_path(
                    "emails",
                    Tree::And(vec![
                        compare("type", "eq", r#""work""#),
                        compare("value", "ew", r#""@example.com""#),
                    ]),
                ),
            ]),
        ),
        valid(
            "precedence",
            r#"title pr or userType eq "Employee" and not (active eq false)"#,
            Tree::Or(vec![
                present("title"),
                Tree::And(vec![
                    compare("userType", "eq", r#""Employee""#),
                    not(compare("active", "eq", "false")),
                ]),
            ]),
        ),
        valid(
            "grouping",
            r#"(title pr or userType eq "Intern") and active eq true"#,
            Tree::And(vec![
                Tree::Or(vec![
                    present("title"),
                    compare("userType", "eq", r#""Intern""#),
                ]),
                compare("active", "eq", "true"),
            ]),
        ),
        valid(
            "nested_value_path",
            r#"emails[(type eq "work" or type eq "home") and not (value ew "@example.org")] or ims[type eq "xmpp" and value co "@example.com"]"#,
            Tree::Or(vec![
                value_path(
                    "emails",
                    Tree::And(vec![
                        Tree::Or(vec![
                            compare("type", "eq", r#""work""#),
                            compare("type", "eq", r#""home""#),
                        ]),
                        not(compare("value", "ew", r#""@example.org""#)),
                    ]),
                ),
                value_path(
                    "ims",
                    Tree::And(vec![
                        compare("type", "eq", r#""xmpp""#),
                        compare("value", "co", r#""@example.com""#),
                    ]),
                ),
            ]),
        ),
        valid(
            "extension_path",
            r#"urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.displayName eq "Grace Hopper""#,
            compare(
                "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.displayName",
                "eq",
                r#""Grace Hopper""#,
            ),
        ),
        valid(
            "long_or_chain",
            or_chain(SCIMERA_MAX_CHAIN),
            or_chain_tree(SCIMERA_MAX_CHAIN),
        ),
        valid(
            "long_literal",
            format!(r#"externalId eq "{long_literal}""#),
            compare("externalId", "eq", &format!(r#""{long_literal}""#)),
        ),
        invalid("missing_value", "userName eq"),
        invalid("unterminated_string", r#"userName eq "ada@example.com"#),
        invalid("invalid_escape", r#"userName eq "ada\x""#),
        invalid("unknown_operator", r#"userName zz "ada@example.com""#),
        invalid("unclosed_group", "(title pr and active eq true"),
        invalid(
            "value_path_in_value_path",
            r#"emails[type[value eq "work"]]"#,
        ),
        invalid("late_error", format!("{} or", or_chain(SCIMERA_MAX_CHAIN))),
    ]
}

pub fn differences() -> Vec<Difference> {
    let long_literal = "a".repeat(8192);
    vec![
        Difference {
            name: "33-term or chain",
            input: or_chain(SCIMERA_MAX_CHAIN + 1),
            expected: or_chain_tree(SCIMERA_MAX_CHAIN + 1),
            scimera_accepts: false,
            scim_v2_accepts: true,
        },
        Difference {
            name: "1025-term or chain",
            input: or_chain(SCIM_V2_MAX_TERMS + 1),
            expected: or_chain_tree(SCIM_V2_MAX_TERMS + 1),
            scimera_accepts: false,
            scim_v2_accepts: false,
        },
        Difference {
            name: "40 nested groups",
            input: format!("{}title pr{}", "(".repeat(40), ")".repeat(40)),
            expected: present("title"),
            scimera_accepts: false,
            scim_v2_accepts: true,
        },
        Difference {
            name: "65 nested groups",
            input: format!("{}title pr{}", "(".repeat(65), ")".repeat(65)),
            expected: present("title"),
            scimera_accepts: false,
            scim_v2_accepts: false,
        },
        Difference {
            name: "string literal over 8 KiB",
            input: format!(r#"externalId eq "{long_literal}""#),
            expected: compare("externalId", "eq", &format!(r#""{long_literal}""#)),
            scimera_accepts: false,
            scim_v2_accepts: true,
        },
        Difference {
            name: "uppercase URN scheme",
            input: r#"URN:ietf:params:scim:schemas:core:2.0:User:userName eq "ada""#.to_owned(),
            expected: compare(
                "URN:ietf:params:scim:schemas:core:2.0:User:userName",
                "eq",
                r#""ada""#,
            ),
            scimera_accepts: false,
            scim_v2_accepts: true,
        },
        Difference {
            name: "slash in schema URN",
            input: "urn:example:hr/people:badge pr".to_owned(),
            expected: present("urn:example:hr/people:badge"),
            scimera_accepts: true,
            scim_v2_accepts: false,
        },
        Difference {
            name: "attribute named true",
            input: "true pr".to_owned(),
            expected: present("true"),
            scimera_accepts: true,
            scim_v2_accepts: false,
        },
        Difference {
            name: "not without a space",
            input: "not(title pr)".to_owned(),
            expected: not(present("title")),
            scimera_accepts: false,
            scim_v2_accepts: false,
        },
    ]
}

fn valid(name: &'static str, input: impl Into<String>, expected: Tree) -> Case {
    Case {
        name,
        input: input.into(),
        expected: Some(expected),
    }
}

fn invalid(name: &'static str, input: impl Into<String>) -> Case {
    Case {
        name,
        input: input.into(),
        expected: None,
    }
}

fn present(path: &str) -> Tree {
    Tree::Present(path.to_owned())
}

fn compare(path: &str, op: &str, json_value: &str) -> Tree {
    Tree::Compare {
        path: path.to_owned(),
        op: op.to_owned(),
        json_value: json_value.to_owned(),
    }
}

fn value_path(path: &str, filter: Tree) -> Tree {
    Tree::ValuePath {
        path: path.to_owned(),
        filter: Box::new(filter),
        sub_attribute: None,
    }
}

fn not(inner: Tree) -> Tree {
    Tree::Not(Box::new(inner))
}

fn or_chain(terms: usize) -> String {
    (0..terms)
        .map(|index| format!(r#"id eq "user-{index:04}""#))
        .collect::<Vec<_>>()
        .join(" or ")
}

fn or_chain_tree(terms: usize) -> Tree {
    Tree::Or(
        (0..terms)
            .map(|index| compare("id", "eq", &format!(r#""user-{index:04}""#)))
            .collect(),
    )
}
