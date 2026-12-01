# MinuxKey — agent guidance

- Read `.specify/memory/constitution.md` before planning or writing code; it is binding.
- Follow the Spec Kit flow for every feature (`/speckit-specify` → `/speckit-plan` → `/speckit-tasks` → `/speckit-implement`).
- The maintainer is an experienced developer who is **new to Rust**: when introducing a Rust
  concept (ownership, borrowing, traits, lifetimes, error handling, FFI), explain it briefly
  and add it to the feature's entry in `docs/journey/`.
- `minuxkey-core` must stay free of OS APIs and `unsafe`; platform code goes in frontend crates.
- Never log or persist typed text.
