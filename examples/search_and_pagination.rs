use scimera::v2::{Paging, Scim, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let users = ["grace", "ada", "edsger"].map(|name| {
        User::builder()
            .id(name)
            .user_name(format!("{name}@example.com"))
            .active(true)
            .build()
    });

    let query = Scim::default().query([
        ("filter", "active eq true"),
        ("attributes", "userName"),
        ("sortBy", "userName"),
        ("startIndex", "2"),
        ("count", "1"),
    ])?;
    let matches = query.select(users)?;
    let page = match query.paging(25)? {
        Paging::Index(page) => page.slice(&matches),
        _ => &matches,
    };
    let response = query.page(page, matches.len())?;

    assert_eq!(response.total_results, Some(3));
    assert_eq!(response.resources.len(), 1);
    assert_eq!(response.resources[0]["userName"], "edsger@example.com");
    Ok(())
}
