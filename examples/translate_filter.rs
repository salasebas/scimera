use scimera::v2::{CompareOp, Filter, Scim, ScimValue, CORE_USER_SCHEMA};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let filter = scim.filter(r#"userName eq "JOSÉ@example.com" and active eq true"#)?;
    let mut binds = Vec::new();
    let sql = to_sql(&scim, &filter, &mut binds).ok_or("this store cannot run the filter")?;

    assert_eq!(sql, "(user_name_key = ? AND active = ?)");
    assert_eq!(binds[0], ScimValue::String("josé@example.com".to_owned()));
    assert_eq!(binds.len(), 2);
    Ok(())
}

/// `user_name_key` stores `Scim::comparison_key` of each `userName`.
fn to_sql(scim: &Scim, filter: &Filter, binds: &mut Vec<ScimValue>) -> Option<String> {
    match filter {
        Filter::Compare {
            path,
            op: CompareOp::Eq,
            value,
        } => {
            let (condition, bind) = match (path.as_str(), value) {
                ("userName", ScimValue::String(name)) => {
                    let key = scim.comparison_key(CORE_USER_SCHEMA, path, name).ok()?;
                    ("user_name_key = ?", ScimValue::String(key.into_owned()))
                }
                ("active", ScimValue::Bool(_)) => ("active = ?", value.clone()),
                _ => return None,
            };
            binds.push(bind);
            Some(condition.to_owned())
        }
        Filter::And(operands) => {
            let conditions = operands
                .iter()
                .map(|operand| to_sql(scim, operand, binds))
                .collect::<Option<Vec<_>>>()?;
            Some(format!("({})", conditions.join(" AND ")))
        }
        _ => None,
    }
}
