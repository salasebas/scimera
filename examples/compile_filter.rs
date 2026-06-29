use scim_rs::v2::Filter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName co "@example.com" and active eq true"#)?;
    let query = filter.compile_to_query_expr()?;

    println!("{query:#?}");
    Ok(())
}
