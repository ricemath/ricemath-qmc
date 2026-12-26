# Bibliography register

Every public function shows where its method comes from. A gap stays visible until it is closed.
`python3 -I tools/bibliography.py --check` finds each fault and says what to write.
`python3 -I tools/bibliography.py --write` makes the generated files: `docs/bibliography/works.bib`,
`docs/pages/bibliography.md`, the `# References` part of each rustdoc comment, a `Sources` line for each
function in `docs/pages/functions.md`, and one line in `README.md`. Do not edit those by hand.

## Files

- `works.toml`: one table for each work, for example `[hammersley1960]` (first author and year). Keys:
  `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they
  exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the
  data were checked and the date, or "no". The register proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`;
  `refs` = list of `{work, locator, read, via, role}`; `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants` or `same-as`
    (a bulk, `_u`, `_into` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the
  equation, the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
  `first-gaps.txt`: the names at the start. It only gets shorter.

## Complete

A function is complete when it is `definition` or `derived`, with the definition or a full derivation in its
section; or another kind with one ref that is not `see-also`, has a locator and has `read` `direct` or `via`;
or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has
`read: none` and `locator: "missing"`.

## Rules

- Write what the code does. Never invent a reference, page or equation.
- A spec citation of a publication has `work: <key>`; its `read` may not say more than the register.
- Write "the formula is published in ...". A paper does not make a work public domain.
- A function whose only named source is a paid standard stays in the gap list with the reason "only a paid
  standard; closed by the owner's decision of 2026-12-25".
