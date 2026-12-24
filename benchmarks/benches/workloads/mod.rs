pub const USERNAME_LOOKUP: &str = r#"userName eq "ada@example.com""#;
pub const COMPOUND_FILTER: &str =
    r#"active eq true and emails[type eq "work" and value ew "@example.com"]"#;
