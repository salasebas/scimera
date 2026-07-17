# RFC 9944 local errata proposals

These are local draft proposals for maintainer and standards review. They have
not been submitted to the RFC Editor, do not have Errata IDs, and therefore
must not appear as `Kind: erratum` entries in the RFC 9944 source manifest.
The official RFC Editor catalog was empty when this Phase 0 draft was prepared.

| Ambiguity | Location | Proposed correction | Status |
|---|---|---|---|
| A-01 | Section 1.3 | Replace “normative schema representations” with wording consistent with the preceding statement that Appendix A and Appendix B are non-normative. | Local draft; Gate A required |
| A-02 / A-35 | Section 6.3.1 and Table 2 | Reconcile `subjectName` case sensitivity and requiredness. The prose says case-insensitive and not required; Table 2 says `caseExact=true` and required. | Local draft; no proposed requiredness until standards review |
| A-03 | Section 6.3.1 response rule | Replace “that multivalued attribute” with “that singular attribute” for `certificateInfo`. | Local draft |
| A-04 | Section 6.3.1 `subjectName` | Change the RFC 5280 Subject citation from Section 4.1.2.4 (Issuer) to Section 4.1.2.6 (Subject). | Local draft |
| A-07 | Section 7.1.3 PassKey | Reconcile Integer type with the six-digit lexical pattern, including values with leading zero. | Local draft; no type change proposed without review |
| A-08 | Section 7.1.3 | Clarify whether nested pairing objects contain SCIM common attributes and provide one valid schema shape consistent with RFC 7643 nesting. | Local draft; blocking |
| A-15 | Tables 3 and 4 | Clarify how `Manufacturer` uniqueness is represented when RFC 7643 permits only `none`, `server`, or `global` on the wire. | Local draft; blocking wire metadata |
| A-16 | Appendix A FDO schema | Align `fdoVoucher` type, mutability, returned, case, and uniqueness metadata with body Table 6. | Local draft |
| A-18 | Section 7.5.1 and Appendix B | Specify EUI-64 as eight colon-separated octets, or state the intended alternative consistently; remove the ambiguous “same form” comparison with 48-bit BLE. | Local draft |
| A-19 | Section 7.6 and appendices | Use one SCIM type for enterprise endpoints and state whether all absolute URI schemes, including `mqtts`, are allowed. | Local draft |
| A-20 | Table 8 | Clarify how `Enterprise` uniqueness is represented within RFC 7643's allowed wire tokens. | Local draft; blocking wire metadata |
| A-21 | Section 7.6.2 | Replace EndpointApp `$id` with EndpointApp `id`. | Local draft |
| A-23 | Appendices A and B | Replace `EndpointApps` with `EndpointApp` in reference types and replace `ref` with `$ref`. | Local draft |
| A-36 | Appendix A Device schema | Align `mudUrl` with the body and Table 1 SCIM String type, or explicitly update the normative body if Reference is intended. | Local draft |
| IANA-link | IANA SCIM Schema URIs registry | Change the `endpointAppsExt` reference from RFC 9944 Section 7.1.3 to Section 7.6. | Local draft; registry correction not submitted |

These drafts preserve the unresolved alternatives documented in the Proposed
ADRs. They are not implementation authority.
