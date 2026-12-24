use scimera::v2::{CompareOp, Filter, Scim, ScimValue};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Scim::default().filter(r#"userName eq "ada@example.com" and active eq true"#)?;
    let mut binds = Vec::new();
    let sql = to_sql(&filter, &mut binds).ok_or("this store cannot run the filter")?;

    assert_eq!(sql, "(lower(user_name) = lower(?) AND active = ?)");
    assert_eq!(binds.len(), 2);
    Ok(())
}

fn to_sql(filter: &Filter, binds: &mut Vec<ScimValue>) -> Option<String> {
    match filter {
        Filter::Compare {
            path,
            op: CompareOp::Eq,
            value,
        } => {
            let condition = match (path.as_str(), value) {
                ("userName", ScimValue::String(_)) => "lower(user_name) = lower(?)",
                ("active", ScimValue::Bool(_)) => "active = ?",
                _ => return None,
            };
            binds.push(value.clone());
            Some(condition.to_owned())
        }
        Filter::And(operands) => {
            let conditions = operands
                .iter()
                .map(|operand| to_sql(operand, binds))
                .collect::<Option<Vec<_>>>()?;
            Some(format!("({})", conditions.join(" AND ")))
        }
        _ => None,
    }
}
