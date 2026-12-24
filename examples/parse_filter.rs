use scimera::v2::Filter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter: Filter = r#"userName eq "ada@example.com""#.parse()?;
    println!("{filter:#?}");
    Ok(())
}
