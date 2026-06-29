# Security Policy

This project is experimental. SCIM implementations often sit on sensitive user
provisioning paths, so do not use this crate as a production authorization or
identity boundary until the relevant APIs are explicitly documented as stable.

## Reporting a Vulnerability

Please report suspected vulnerabilities privately through GitHub Security
Advisories for this repository once enabled. Until then, open a minimal public
issue that does not include exploit details and ask for a private disclosure
channel.

## Scope

Security-sensitive behavior includes schema validation, attribute filtering,
patch operation handling, tenant isolation, identifier handling, and any future
HTTP or storage integrations.
