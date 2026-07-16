use scim_rs::v2::{ListQuery, ListResponse, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([
        ("filter", "active eq true"),
        ("attributes", "userName,displayName"),
        ("sortBy", "userName"),
        ("sortOrder", "ascending"),
        ("startIndex", "1"),
        ("count", "25"),
    ])?;

    let pagination = query.pagination(25)?;
    let projection = query.projection()?;
    let sort = query.sort_spec()?;
    assert!(pagination.is_some());
    assert!(sort.is_some());
    assert_eq!(projection.attributes().len(), 2);

    let user = User::builder()
        .id("2819c223")
        .user_name("ada@example.com")
        .display_name("Ada Lovelace")
        .active(true)
        .build();
    let response = ListResponse::page(vec![user], 1, 1)?;
    response.validate()?;

    Ok(())
}
