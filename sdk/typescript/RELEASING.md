# SDK compatibility

## Versioning

Semver against protocol v1 (see the SDK README's stability section):

- **Patch** for fixes that change no types and no wire shape.
- **Minor** for new methods, new events, and new optional fields.
- **Major** only for a protocol major bump, which the handshake rejects rather
  than half-supporting.

Two mechanical guards make a schema change hard to land halfway, and both run in
CI: a Rust test fails if a variant or field is missing from
`sdk/typescript/src/protocol.ts`, and a Node test fails if the tag sets diverge.

## Platform support

macOS and Linux are exercised end to end. Windows compiles and is wired up (the
bridge uses a named pipe, and the SDK derives the same pipe name, pinned by
tests on both sides) but has no live coverage yet. Do not describe it as
supported until something actually runs there.
