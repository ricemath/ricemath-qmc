# Changelog

## Unreleased

- Repository seeded from the ricemath-cosmo seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64), `Error`, the exact integer core (truncation of an exact
  fraction), `mix64` and `dimension_seed`, the generated tables of the 1000 primes and of the Sobol
  coordinates.
- `radical_inverse`, `radical_inverse_exact`, `van_der_corput`, `unit_from_u64`, `halton_point` and
  `nth_prime`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 17 functions; fixtures for all of them from an exact oracle, mpmath and
  scipy; fixture and spec checks in the gate.
