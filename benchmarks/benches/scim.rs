use std::hint::black_box;
use std::time::{Duration, Instant};

use scimera::v2::{
    group::Member, user::Email, Filter, Group, PatchApplier, PatchRequest, SchemaRegistry,
    ScimError, User,
};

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

    let registry = SchemaRegistry::scim_v2();
    let applier = PatchApplier::new();
    let user = User::builder()
        .id("user-000")
        .user_name("ada@example.com")
        .display_name("Ada Lovelace")
        .active(true)
        .email_attr(Email {
            value: Some("ada@home.example".to_owned()),
            type_: Some("home".to_owned()),
            ..Email::default()
        })
        .email("ada@example.com")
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
    let user_patch = PatchRequest::from_json_str(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "replace", "path": "displayName", "value": "Ada Byron"}]
        }"#,
    )?;
    let group_patch = PatchRequest::from_json_str(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "remove", "path": "members[value eq \"user-255\"]"}]
        }"#,
    )?;

    let lookup = Filter::parse(USERNAME_LOOKUP)?;
    let compound = Filter::parse(COMPOUND_FILTER)?;
    assert!(lookup.evaluate_user_with_registry(&user, &registry)?);
    assert!(compound.evaluate_user_with_registry(&user, &registry)?);
    let mut nonmatching_user = user.clone();
    nonmatching_user.user_name = Some("grace@example.com".to_owned());
    nonmatching_user.emails.swap_remove(1);
    assert!(!lookup.evaluate_user_with_registry(&nonmatching_user, &registry)?);
    assert!(!compound.evaluate_user_with_registry(&nonmatching_user, &registry)?);
    registry.validate_user(&user)?;
    registry.validate_group(&group)?;

    let mut updated_user = user.clone();
    applier.apply_validated_to_user(&mut updated_user, user_patch.clone())?;
    assert_eq!(
        updated_user,
        User {
            display_name: Some("Ada Byron".to_owned()),
            ..user.clone()
        }
    );
    let mut updated_group = group.clone();
    applier.apply_validated_to_group(&mut updated_group, group_patch.clone())?;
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
        Filter::parse,
    )?;
    measure(
        "filter/parse_compound",
        batch_count,
        || COMPOUND_FILTER,
        Filter::parse,
    )?;
    measure(
        "filter/evaluate_compound",
        batch_count,
        || (&compound, &user, &registry),
        |(filter, user, registry)| filter.evaluate_user_with_registry(user, registry),
    )?;
    measure(
        "filter/parse_evaluate_compound",
        batch_count,
        || (COMPOUND_FILTER, &user, &registry),
        |(input, user, registry)| Filter::parse(input)?.evaluate_user_with_registry(user, registry),
    )?;
    measure(
        "validate/user",
        batch_count,
        || (&registry, &user),
        |(registry, user)| registry.validate_user(user),
    )?;
    measure(
        "validate/group",
        batch_count,
        || (&registry, &group),
        |(registry, group)| registry.validate_group(group),
    )?;
    measure(
        "patch/user",
        batch_count,
        || (user.clone(), user_patch.clone()),
        |(mut user, patch)| {
            applier.apply_validated_to_user(&mut user, patch)?;
            Ok(user)
        },
    )?;
    measure(
        "patch/group",
        batch_count,
        || (group.clone(), group_patch.clone()),
        |(mut group, patch)| {
            applier.apply_validated_to_group(&mut group, patch)?;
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
