use scimera::v2::Filter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName eq "sebas@example.com""#)?;
    println!("{filter:#?}");
    Ok(())
}
