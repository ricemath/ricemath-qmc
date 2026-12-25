# Sources and methods

Each public function names where its method comes from.
A gap stays visible until it is closed.

## Works

### bratley1988

Bratley, P.; Fox, B. L. (1988) Algorithm 659: Implementing Sobol's quasirandom sequence generator, ACM Transactions on Mathematical Software 14(1), 88-100, doi `10.1145/42288.214372`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `sobol_point_u64`.

### cranley1976

Cranley, R.; Patterson, T. N. L. (1976) Randomization of Number Theoretic Methods for Multiple Integration, SIAM Journal on Numerical Analysis 13(6), 904-914, doi `10.1137/0713071`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `shifted_lattice_point`.

### halton1960

Halton, J. H. (1960) On the efficiency of certain quasi-random sequences of points in evaluating multi-dimensional integrals, Numerische Mathematik 2(1), 84-90, doi `10.1007/bf01386213`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `halton_point`, `radical_inverse`, `radical_inverse_exact`.

### hammersley1960

Hammersley, J. M. (1960) MONTE CARLO METHODS FOR SOLVING MULTIVARIABLE PROBLEMS, Annals of the New York Academy of Sciences 86(3), 844-874, doi `10.1111/j.1749-6632.1960.tb42846.x`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `hammersley_point`.

### hickernell1998

Hickernell, F. (1998) A generalized discrepancy and quadrature error bound, Mathematics of Computation 67(221), 299-322, doi `10.1090/s0025-5718-98-00894-1`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `centered_discrepancy_squared`, `symmetric_discrepancy_squared`, `unanchored_discrepancy_squared`, `weighted_centered_discrepancy_squared`, `weighted_l2_star_discrepancy_squared`, `wrap_around_discrepancy_squared`.

### hlawka1962

Hlawka, E. (1962) Zur angenäherten Berechnung mehrfacher Integrale, Monatshefte für Mathematik 66(2), 140-151, doi `10.1007/bf01387711`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `korobov_generator`, `lattice_point`.

### kocis1997

Kocis, L.; Whiten, W. J. (1997) Computational investigations of low-discrepancy sequences, ACM Transactions on Mathematical Software 23(2), 266-294, doi `10.1145/264029.264064`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `leaped_halton_point`.

### owen1995

Owen, A. B. (1995) Randomly Permuted (t,m,s)-Nets and (t, s)-Sequences, Lecture Notes in Statistics, 299-317, doi `10.1007/978-1-4612-2552-2_19`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `owen_scramble_u64`, `owen_sobol_point`, `owen_van_der_corput`.

### sloan1994

Sloan, I. H.; Joe, S. (1994) Lattice Methods for Multiple Integration, Oxford University Press, doi `10.1093/oso/9780198534723.001.0001`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `lattice_point`.

### sobol1967

Sobol', I. M. (1967) On the distribution of points in a cube and the approximate evaluation of integrals, USSR Computational Mathematics and Mathematical Physics 7(4), 86-112, doi `10.1016/0041-5553(67)90144-9`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `sobol_point_u64`.

### steele2014

Steele, G. L.; Lea, D.; Flood, C. H. (2014) Fast splittable pseudorandom number generators, ACM SIGPLAN Notices 49(10), 453-472, doi `10.1145/2714064.2660195`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `mix64`.

### zhou2013

Zhou, Y. D.; Fang, K. T.; Ning, J. H. (2013) Mixture discrepancy for quasi-random point sets, Journal of Complexity 29(3-4), 283-301, doi `10.1016/j.jco.2012.11.006`.

Publication data checked: Crossref register, 2026-12-25.
Nobody read this work for this library. Its data come from the register; the work is named as the place where the method is published.

Functions: `mixture_discrepancy_squared`.

## Gaps

A function in this list has no complete source or derivation yet.

- `cbc_generator`: no source read and no derivation written
- `centered_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `centered_discrepancy_squared_batch`: same as centered_discrepancy_squared, which is a gap
- `digital_shift_sobol_point`: uses the Sobol point sobol_point_u64, which is a gap
- `l2_star_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `l2_star_discrepancy_squared_batch`: same as l2_star_discrepancy_squared, which is a gap
- `lattice_criterion`: no source read and no derivation written
- `lms_sobol_point`: uses the Sobol point sobol_point_u64, which is a gap
- `lms_sobol_point_u64`: same as lms_sobol_point, which is a gap
- `mix64`: constants not traced to a source that was read; Steele, Lea and Flood (2014) not read
- `mixture_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `mixture_discrepancy_squared_batch`: same as mixture_discrepancy_squared, which is a gap
- `owen_sobol_point`: uses the Sobol point sobol_point_u64, which is a gap
- `sobol_point`: same as sobol_point_u64, which is a gap
- `sobol_point_u64`: formula and recurrence are published in works that nobody read; no full derivation written
- `star_discrepancy_1d`: no source read and no derivation written
- `star_discrepancy_2d`: no source read and no derivation written
- `symmetric_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `unanchored_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `weighted_centered_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `weighted_l2_star_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `wrap_around_discrepancy_squared`: formula is published in a work that nobody read; no full derivation written
- `wrap_around_discrepancy_squared_batch`: same as wrap_around_discrepancy_squared, which is a gap
