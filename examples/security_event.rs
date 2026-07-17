use scimera::v2::{
    SecurityEventClaims, SecurityEventPayload, SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_str(
        r#"{
          "jti": "4d3559ec67504aaba65d40b0363faad8",
          "iat": 1458496404,
          "iss": "https://scim.example.com",
          "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"],
          "sub_id": {
            "format": "scim",
            "uri": "/Users/44f6142df96bd6ab61e7521d9",
            "externalId": "jdoe"
          },
          "events": {
            "urn:ietf:params:scim:event:prov:create:notice": {
              "attributes": ["id", "userName", "emails"]
            }
          }
        }"#,
    )?;
    claims.validate()?;

    if let Some(SecurityEventPayload::ProvisioningCreateNotice(payload)) =
        claims.events.get(SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE)
    {
        let attribute_count = payload.attributes.as_ref().map_or(0, Vec::len);
        println!(
            "decoded {} notice attributes for {}",
            attribute_count, claims.sub_id.uri
        );
    }

    Ok(())
}
