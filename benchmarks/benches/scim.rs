use std::hint::black_box;
use std::time::{Duration, Instant};

use scimera::v2::{Email, Group, Member, ResourceOperation, Scim, ScimError, User};

const USERNAME_LOOKUP: &str = r#"userName eq "ada@example.com""#;
const COMPOUND_FILTER: &str =
    r#"active eq true and emails[type eq "work" and value ew "@example.com"]"#;
const MEMBER_COUNT: usize = 256;
const BATCH_SIZE: u32 = 32;
const BATCH_COUNT: u32 = 512;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut batch_count = BATCH_COUNT;
    for argument in std::env::args().skip(1) {
        match argument.as_str() {
            "--bench" => {}
            "--smoke" => batch_count = 1,
            _ => return Err(format!("unknown benchmark argument: {argument}").into()),
        }
    }

    let scim = Scim::default();
    let checked = ResourceOperation::PatchResult;
    let user = User::builder()
        .id("user-000")
        .user_name("ada@example.com")
        .display_name("Ada Lovelace")
        .active(true)
        .email(Email {
            value: Some("ada@home.example".to_owned()),
            type_: Some("home".to_owned()),
            ..Email::default()
        })
        .work_email("ada@example.com")
        .build();
    let group = Group {
        members: (0..MEMBER_COUNT)
            .map(|index| Member {
                value: Some(format!("user-{index:03}").into()),
                ref_: Some(format!("https://scim.example.com/Users/user-{index:03}")),
                type_: Some("User".to_owned()),
                ..Member::default()
            })
            .collect(),
        ..Group::builder()
            .id("group-000")
            .display_name("Engineering")
            .build()
    };
    let user_patch = scim.patch(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "replace", "path": "displayName", "value": "Ada Byron"}]
        }"#,
    )?;
    let group_patch = scim.patch(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "remove", "path": "members[value eq \"user-255\"]"}]
        }"#,
    )?;

    let lookup = scim.filter(USERNAME_LOOKUP)?;
    let compound = scim.filter(COMPOUND_FILTER)?;
    assert!(scim.matches(&lookup, &user)?);
    assert!(scim.matches(&compound, &user)?);
    let mut nonmatching_user = user.clone();
    nonmatching_user.user_name = Some("grace@example.com".to_owned());
    nonmatching_user.emails.swap_remove(1);
    assert!(!scim.matches(&lookup, &nonmatching_user)?);
    assert!(!scim.matches(&compound, &nonmatching_user)?);
    scim.validate_tolerant(&user, checked)?;
    scim.validate_tolerant(&group, checked)?;

    let mut updated_user = user.clone();
    user_patch.apply(&mut updated_user)?;
    assert_eq!(
        updated_user,
        User {
            display_name: Some("Ada Byron".to_owned()),
            ..user.clone()
        }
    );
    let mut updated_group = group.clone();
    group_patch.apply(&mut updated_group)?;
    assert_eq!(
        updated_group,
        Group {
            members: group.members[..MEMBER_COUNT - 1].to_vec(),
            ..group.clone()
        }
    );

    println!("{:<32} {:>10}", "workload", "ns/op");
    measure(
        "filter/parse_username",
        batch_count,
        || USERNAME_LOOKUP,
        |input| scim.filter(input),
    )?;
    measure(
        "filter/parse_compound",
        batch_count,
        || COMPOUND_FILTER,
        |input| scim.filter(input),
    )?;
    measure(
        "filter/evaluate_compound",
        batch_count,
        || (&compound, &user),
        |(filter, user)| scim.matches(filter, user),
    )?;
    measure(
        "filter/parse_evaluate_compound",
        batch_count,
        || (COMPOUND_FILTER, &user),
        |(input, user)| scim.matches(&scim.filter(input)?, user),
    )?;
    measure(
        "validate/user",
        batch_count,
        || &user,
        |user| scim.validate_tolerant(user, checked),
    )?;
    measure(
        "validate/group",
        batch_count,
        || &group,
        |group| scim.validate_tolerant(group, checked),
    )?;
    measure(
        "patch/user",
        batch_count,
        || user.clone(),
        |mut user| {
            user_patch.apply(&mut user)?;
            Ok(user)
        },
    )?;
    measure(
        "patch/group",
        batch_count,
        || group.clone(),
        |mut group| {
            group_patch.apply(&mut group)?;
            Ok(group)
        },
    )?;

    Ok(())
}

fn measure<Input, Output>(
    name: &str,
    batch_count: u32,
    setup: impl Fn() -> Input,
    run: impl Fn(Input) -> Result<Output, ScimError>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut elapsed = Duration::ZERO;
    let mut inputs = Vec::with_capacity(BATCH_SIZE as usize);
    let mut outputs = Vec::with_capacity(BATCH_SIZE as usize);
    for batch in 0..=batch_count {
        inputs.extend((0..BATCH_SIZE).map(|_| setup()));
        let start = Instant::now();
        for input in inputs.drain(..) {
            let output = run(black_box(input)).map_err(|error| format!("{name}: {error}"))?;
            outputs.push(black_box(output));
        }
        let duration = start.elapsed();
        if batch > 0 {
            elapsed += duration;
        }
        outputs.clear();
    }

    let operations = f64::from(batch_count * BATCH_SIZE);
    let nanos_per_operation = elapsed.as_secs_f64() * 1e9 / operations;
    println!("{name:<32} {nanos_per_operation:10.1}");
    Ok(())
}
