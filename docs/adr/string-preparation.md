# String preparation before comparison

## Context

[RFC 7644 §5](https://www.rfc-editor.org/rfc/rfc7644.html#section-5) requires
the RFC 7613 rules for `userName` and `password`.
[§7.8](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.8) requires every
Unicode string to be prepared before comparison, and it names no algorithm for
the others. Filters compare stored data, so one odd value must not fail a
search.

## Options

1. PRECIS rules written here over Unicode data from ICU4X.
2. `precis-profiles` 0.2.0. It classifies code points with Unicode 6.3, so it
   rejects the password `🤔`. It also rejects valid Hebrew and Arabic names that
   have a combining mark inside a word.
3. Unicode tables generated and kept in this repository.

For values that a profile rejects, the choices were a key for every value or an
error during the search.

## Current choice

Option 1, with a key for every value.

| # | Decision | Source |
|---|---|---|
| 1 | `userName` uses `UsernameCaseMapped`, also when a schema sets `caseExact` to true. Each code point is lowercased alone. The profile applies to each part between spaces. RFC 7643 §4.1.1 defines `userName` and `password` as singular, so a schema that makes them lists has no defined rule | [RFC 7643 §4.1.1](https://www.rfc-editor.org/rfc/rfc7643.html#section-4.1.1), [RFC 7613 §§3.1, 3.2, and 3.6](https://www.rfc-editor.org/rfc/rfc7613.html#section-3), [RFC 8265 Appendix A](https://www.rfc-editor.org/rfc/rfc8265.html#appendix-A) |
| 2 | `password` uses `OpaqueString`, whatever type a schema gives it, and has no public comparison key | [RFC 7613 §4.2](https://www.rfc-editor.org/rfc/rfc7613.html#section-4.2) |
| 3 | A String with `caseExact` false is decomposed, case folded one code point to one, and composed | Project policy |
| 4 | A String with `caseExact` true is composed (NFC) | Project policy for [RFC 7644 §7.8](https://www.rfc-editor.org/rfc/rfc7644.html#section-7.8) |
| 5 | Reference and Binary stay unchanged, whatever `caseExact` says | [RFC 7643 §§2.3.6 and 2.3.7](https://www.rfc-editor.org/rfc/rfc7643.html#section-2.3.6) |
| 6 | Keys are ordered by code point | Project policy |
| 7 | Every value has a key. A rejected name never gets the key of an accepted one | Project policy |
| 8 | `PreparedUserName` and `PreparedPassword` return 400 `invalidValue` for a rejected value | [RFC 7613 §§3.2 and 4.2](https://www.rfc-editor.org/rfc/rfc7613.html#section-3.2) |
| 9 | The ICU4X crates are plain dependencies, not a feature | [RFC 7644 §5](https://www.rfc-editor.org/rfc/rfc7644.html#section-5) is a MUST |

RFC 7613 prefers case folding for names, but folding would join `fussball` with
`fußball`, and §3.6 keeps them apart. RFC 8265 made the same change. RFC 7613
stays the rule because RFC 7644 cites it.

Decisions 1 and 2 reapply a profile until its output is stable, as
[RFC 8264 §7](https://www.rfc-editor.org/rfc/rfc8264.html#section-7) recommends.

## When to change it

- **1 and 2:** an update to RFC 7644 that cites RFC 8265.
- **3, 4, and 6:** a SCIM RFC that names an algorithm, or clients that need
  dictionary order.
- **5:** an erratum that changes the two types.
- **7 and 8:** an RFC rule about values that cannot be prepared.
- **9:** a maintained PRECIS crate that follows current Unicode.

## Consequences

- Equality, substrings, and order all work on one text key, so a database can
  store it.
- Filters, sorting, PATCH, and query mappings use the same key, so a PATCH filter
  selects every item whose key equals that of the literal.
- `é` sorts after `z`, and `straße` does not match `STRASSE`.
- Keys can change when the ICU4X crates move to a new Unicode version. The
  application's lockfile decides that. Adapters then recompute what they stored.
- The ICU4X crates add 28 packages to the lockfile.
