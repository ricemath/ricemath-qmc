package Math::RiceMath::Qmc;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Qmc::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
my @functions = map { [ split /[|]/xms, $_ ] } split /\n/xms, <<'FUNCTIONS';
weighted_l2_star_discrepancy_squared|rm_qmc_weighted_l2_star_discrepancy_squared|points:f[] dim:z weights:f[]|f
weighted_centered_discrepancy_squared|rm_qmc_weighted_centered_discrepancy_squared|points:f[] dim:z weights:f[]|f
symmetric_discrepancy_squared|rm_qmc_symmetric_discrepancy_squared|points:f[] dim:z|f
unanchored_discrepancy_squared|rm_qmc_unanchored_discrepancy_squared|points:f[] dim:z|f
l2_star_discrepancy_squared|rm_qmc_l2_star_discrepancy_squared|points:f[] dim:z|f
centered_discrepancy_squared|rm_qmc_centered_discrepancy_squared|points:f[] dim:z|f
wrap_around_discrepancy_squared|rm_qmc_wrap_around_discrepancy_squared|points:f[] dim:z|f
mixture_discrepancy_squared|rm_qmc_mixture_discrepancy_squared|points:f[] dim:z|f
star_discrepancy_1d|rm_qmc_star_discrepancy_1d|points:f[] work:f[]|f
star_discrepancy_2d|rm_qmc_star_discrepancy_2d|points:f[] work:f[]|f
mix64|rm_qmc_mix64|x:u|u
dimension_seed|rm_qmc_dimension_seed|seed:u j:z|u
lattice_point|rm_qmc_lattice_point|n:u n_points:u generator:u[] out:f[]|void
korobov_generator|rm_qmc_korobov_generator|a:u n_points:u out:u[]|void
shifted_lattice_point|rm_qmc_shifted_lattice_point|n:u n_points:u generator:u[] shift:f[] out:f[]|void
cbc_generator|rm_qmc_cbc_generator|n_points:u weights:f[] out:u[] work:f[]|f
lattice_criterion|rm_qmc_lattice_criterion|n_points:u generator:u[] weights:f[]|f
embedded_lattice_point|rm_qmc_embedded_lattice_point|i:u m_max:b generator:u[] out:f[]|void
embedded_lattice_point_u64|rm_qmc_embedded_lattice_point_u64|i:u m_max:b generator:u[] out:u[]|void
owen_scramble_u64|rm_qmc_owen_scramble_u64|x:u seed:u|u
owen_van_der_corput|rm_qmc_owen_van_der_corput|n:u seed:u|f
radical_inverse_exact|rm_qmc_radical_inverse_exact|n:u base:b|r
radical_inverse|rm_qmc_radical_inverse|n:u base:b|f
van_der_corput|rm_qmc_van_der_corput|n:u|f
unit_from_u64|rm_qmc_unit_from_u64|x:u|f
nth_prime|rm_qmc_nth_prime|j:z|b
halton_point|rm_qmc_halton_point|n:u out:f[]|void
hammersley_point|rm_qmc_hammersley_point|i:u n_points:u out:f[]|void
halton_points|rm_qmc_halton_points|start:u dim:z out:f[]|void
scrambled_radical_inverse|rm_qmc_scrambled_radical_inverse|n:u base:b seed:u|f
scrambled_halton_point|rm_qmc_scrambled_halton_point|n:u seed:u out:f[]|void
leaped_halton_point|rm_qmc_leaped_halton_point|n:u leap:u out:f[]|void
permuted_radical_inverse|rm_qmc_permuted_radical_inverse|n:u base:b seed:u|f
permuted_halton_point|rm_qmc_permuted_halton_point|n:u seed:u out:f[]|void
owen_sobol_point|rm_qmc_owen_sobol_point|n:u seed:u out:f[]|void
digital_shift_sobol_point|rm_qmc_digital_shift_sobol_point|n:u seed:u out:f[]|void
lms_sobol_point_u64|rm_qmc_lms_sobol_point_u64|n:u seed:u out:u[]|void
lms_sobol_point|rm_qmc_lms_sobol_point|n:u seed:u out:f[]|void
sobol_point_u64|rm_qmc_sobol_point_u64|n:u out:u[]|void
sobol_point|rm_qmc_sobol_point|n:u out:f[]|void
interlaced_sobol_point_u64|rm_qmc_interlaced_sobol_point_u64|n:u alpha:b out:u[]|void
interlaced_sobol_point|rm_qmc_interlaced_sobol_point|n:u alpha:b out:f[]|void
sobol_point_u64_with|rm_qmc_sobol_point_u64_with|table:t n:u out:u[]|void
sobol_point_with|rm_qmc_sobol_point_with|table:t n:u out:f[]|void
sobol_points_with|rm_qmc_sobol_points_with|table:t start:u count:z out:f[]|void
sobol_table_init|rm_qmc_sobol_table_init|dim:z|t
FUNCTIONS

for my $row (@functions) {
    my ( $name, $cname, $args, $result ) = @{$row};
    for my $suffix ( q{}, ( $args =~ /:f/xms || $result eq 'f' ? '_f32' : () ) ) {
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install public subs from the ABI table.
        no strict 'refs';
        *{$public}
            = Math::RiceMath::Qmc::FFI->binding( $cname . $suffix, $args, $result, length $suffix );
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Qmc - Quasi-Monte Carlo points, scrambling, lattice rules and discrepancies

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Qmc qw(van_der_corput lattice_point);
    printf "van der Corput: %.6f\n", van_der_corput(3);
    my $point = [0, 0];
    lattice_point(1, 8, [1, 3], $point);
    printf "lattice: %.6f %.6f\n", @{$point};

This prints C<van der Corput: 0.750000> and C<lattice: 0.125000 0.375000> on separate lines.

=head1 DESCRIPTION

This module calculates quasi-Monte Carlo points and point-set discrepancies.
It makes van der Corput, Halton, Hammersley and Sobol points and rank-1 lattice rules.
It also scrambles points and measures how evenly a set of points covers a space.
All quantities have no unit.

It calls the verified Rust core through the C shared library C<ricemath-qmc-capi>.
L<FFI::Platypus> connects Perl to that library. The first function call loads it.
Get prebuilt binaries at L<https://github.com/ricemath/ricemath-qmc/releases>.
Set C<RICEMATH_QMC_LIB> to the shared library path if the loader cannot find it.

Sobol uses this library's own direction numbers in natural index order.
These differ from the numbers of Joe and Kuo. Quality in high dimensions is not tuned.
Affine Halton scrambling does not choose from all digit permutations.
Permuted Halton uses a full shuffle and supports the first 54 prime bases.

=head1 INSTALLATION

Install a prebuilt C<ricemath-qmc-capi> shared library from
L<https://github.com/ricemath/ricemath-qmc/releases>.
Install it on the library search path, or set C<RICEMATH_QMC_LIB> to its file path.
Use C<libricemath_qmc_capi.so> on Linux or C<libricemath_qmc_capi.dylib> on macOS.
Use C<ricemath_qmc_capi.dll> or C<libricemath_qmc_capi.dll> on Windows.
Then install the Perl module:

    cpanm Math::RiceMath::Qmc

Perl 5.20 or later and FFI::Platypus 2.00 or later are required.
FFI::Platypus is the only runtime dependency beyond Perl and its core modules.
The loader checks C<RICEMATH_QMC_LIB> first. It then checks optional
C<Alien::RiceMath>, installed share directories, optional C<FFI::CheckLib>,
system library paths and the repository's C<target/release/> folder.

=head1 EXPORTS

Nothing is exported by default. List the names you need from C<@EXPORT_OK>:

    use Math::RiceMath::Qmc qw(halton_point centered_discrepancy_squared);

=head1 FUNCTIONS

All array arguments are array references. Allocate C<out> and C<work> before a call.
A successful call replaces their elements. A failed call leaves them unchanged.
Point arrays are flat, with one point after another.
Names with C<_f32> use single precision. Other floating functions use double precision.
The C<_f32> entries below use the domains, errors and output layout of their linked base function.
Error names below are under C<Math::RiceMath::Qmc::Error::>.
All calls can also raise the loader or binding errors in L</ERRORS>.
Examples assume the named functions have been imported.

=head2 weighted_l2_star_discrepancy_squared

Tells how uneven a set of points is, with a weight for each dimension, from the corner at 0. Use it when some dimensions matter more than others.
Call: C<weighted_l2_star_discrepancy_squared(points, dim, weights)>. Inputs:  C<points>: array reference; the points; one point after another. Its length is a multiple of C<dim>. Each number is from 0 to 1.  C<dim>: integer; the count of numbers in one point; a positive whole number.  C<weights>: array reference; one number for each dimension. Each is finite and not below 0.
Returns: Scalar number. The squared weighted discrepancy, a number without a unit. A small negative value can occur because of rounding. Errors: C<InvalidInput>: C<dim> is 0, or C<points> is empty or has a wrong length, or a coordinate is not from 0 to 1, or C<weights> has a length other than C<dim>, or a weight is below 0 or not finite. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", weighted_l2_star_discrepancy_squared( $points, 2, [ 1, 0.5 ] );

=head2 weighted_l2_star_discrepancy_squared_f32

Single-precision form of L</weighted_l2_star_discrepancy_squared>. Call: C<weighted_l2_star_discrepancy_squared_f32(points, dim, weights)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", weighted_l2_star_discrepancy_squared_f32( $points, 2, [ 1, 0.5 ] );

=head2 weighted_centered_discrepancy_squared

Tells how uneven a set of points is, with a weight for each dimension, from the centre of the cube. Use it when some dimensions matter more than others.
Call: C<weighted_centered_discrepancy_squared(points, dim, weights)>. Inputs:  C<points>: array reference; the points; one point after another. Its length is a multiple of C<dim>. Each number is from 0 to 1.  C<dim>: integer; the count of numbers in one point; a positive whole number.  C<weights>: array reference; one number for each dimension. Each is finite and not below 0.
Returns: Scalar number. The squared weighted centered discrepancy, a number without a unit. A small negative value can occur because of rounding. Errors: C<InvalidInput>: C<dim> is 0, or C<points> is empty or has a wrong length, or a coordinate is not from 0 to 1, or C<weights> has a length other than C<dim>, or a weight is below 0 or not finite. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", weighted_centered_discrepancy_squared( $points, 2, [ 1, 0.5 ] );

=head2 weighted_centered_discrepancy_squared_f32

Single-precision form of L</weighted_centered_discrepancy_squared>. Call: C<weighted_centered_discrepancy_squared_f32(points, dim, weights)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", weighted_centered_discrepancy_squared_f32( $points, 2, [ 1, 0.5 ] );

=head2 symmetric_discrepancy_squared

Tells how uneven a set of points is, when the cube is treated as symmetric. Use it as a second opinion next to the other discrepancies.
Call: C<symmetric_discrepancy_squared(points, dim)>. Inputs:  C<points>: array reference; the points; one point after another. Its length is a multiple of C<dim>. Each number is from 0 to 1.  C<dim>: integer; the count of numbers in one point; a positive whole number.
Returns: Scalar number. The squared symmetric discrepancy, a number without a unit. A small negative value can occur because of rounding. Errors: C<InvalidInput>: C<dim> is 0, or C<points> is empty or has a wrong length, or a coordinate is not from 0 to 1. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", symmetric_discrepancy_squared( $points, 2 );

=head2 symmetric_discrepancy_squared_f32

Single-precision form of L</symmetric_discrepancy_squared>. Call: C<symmetric_discrepancy_squared_f32(points, dim)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", symmetric_discrepancy_squared_f32( $points, 2 );

=head2 unanchored_discrepancy_squared

Tells how uneven a set of points is, with boxes that need not touch a corner. Use it as a second opinion next to the other discrepancies.
Call: C<unanchored_discrepancy_squared(points, dim)>. Inputs:  C<points>: array reference; the points; one point after another. Its length is a multiple of C<dim>. Each number is from 0 to 1.  C<dim>: integer; the count of numbers in one point; a positive whole number.
Returns: Scalar number. The squared unanchored discrepancy, a number without a unit. A small negative value can occur because of rounding. Errors: C<InvalidInput>: C<dim> is 0, or C<points> is empty or has a wrong length, or a coordinate is not from 0 to 1. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", unanchored_discrepancy_squared( $points, 2 );

=head2 unanchored_discrepancy_squared_f32

Single-precision form of L</unanchored_discrepancy_squared>. Call: C<unanchored_discrepancy_squared_f32(points, dim)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", unanchored_discrepancy_squared_f32( $points, 2 );

=head2 l2_star_discrepancy_squared

Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.
Call: C<l2_star_discrepancy_squared(points, dim)>. Inputs:  C<points>: array reference; a list of floats; one point after another. Each number is from 0 to 1. The length must be a positive multiple of C<dim>.  C<dim>: integer; the count of numbers in one point; a whole number of 1 or more.
Returns: Scalar number. A float that is 0 or more. It is the square of the discrepancy. Errors: C<InvalidInput>: C<dim> is 0, or the length of C<points> is not a positive multiple of C<dim>, or a number is not a number or is outside 0 to 1. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", l2_star_discrepancy_squared( $points, 2 );

=head2 l2_star_discrepancy_squared_f32

Single-precision form of L</l2_star_discrepancy_squared>. Call: C<l2_star_discrepancy_squared_f32(points, dim)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", l2_star_discrepancy_squared_f32( $points, 2 );

=head2 centered_discrepancy_squared

Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.
Call: C<centered_discrepancy_squared(points, dim)>. Inputs:  C<points>: array reference; a list of floats; one point after another. Each number is from 0 to 1. The length must be a positive multiple of C<dim>.  C<dim>: integer; the count of numbers in one point; a whole number of 1 or more.
Returns: Scalar number. A float that is 0 or more. It is the square of the discrepancy. Errors: C<InvalidInput>: C<dim> is 0, or the length of C<points> is not a positive multiple of C<dim>, or a number is not a number or is outside 0 to 1. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", centered_discrepancy_squared( $points, 2 );

=head2 centered_discrepancy_squared_f32

Single-precision form of L</centered_discrepancy_squared>. Call: C<centered_discrepancy_squared_f32(points, dim)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", centered_discrepancy_squared_f32( $points, 2 );

=head2 wrap_around_discrepancy_squared

Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.
Call: C<wrap_around_discrepancy_squared(points, dim)>. Inputs:  C<points>: array reference; a list of floats; one point after another. Each number is from 0 to 1. The length must be a positive multiple of C<dim>.  C<dim>: integer; the count of numbers in one point; a whole number of 1 or more.
Returns: Scalar number. A float that is 0 or more. It is the square of the discrepancy. Errors: C<InvalidInput>: C<dim> is 0, or the length of C<points> is not a positive multiple of C<dim>, or a number is not a number or is outside 0 to 1. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", wrap_around_discrepancy_squared( $points, 2 );

=head2 wrap_around_discrepancy_squared_f32

Single-precision form of L</wrap_around_discrepancy_squared>. Call: C<wrap_around_discrepancy_squared_f32(points, dim)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", wrap_around_discrepancy_squared_f32( $points, 2 );

=head2 mixture_discrepancy_squared

Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.
Call: C<mixture_discrepancy_squared(points, dim)>. Inputs:  C<points>: array reference; a list of floats; one point after another. Each number is from 0 to 1. The length must be a positive multiple of C<dim>.  C<dim>: integer; the count of numbers in one point; a whole number of 1 or more.
Returns: Scalar number. A float that is 0 or more. It is the square of the discrepancy. Errors: C<InvalidInput>: C<dim> is 0, or the length of C<points> is not a positive multiple of C<dim>, or a number is not a number or is outside 0 to 1. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", mixture_discrepancy_squared( $points, 2 );

=head2 mixture_discrepancy_squared_f32

Single-precision form of L</mixture_discrepancy_squared>. Call: C<mixture_discrepancy_squared_f32(points, dim)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", mixture_discrepancy_squared_f32( $points, 2 );

=head2 star_discrepancy_1d

Gives the star discrepancy of points on a line. This is the discrepancy itself, not its square. Use it for a quick check of one-dimensional points.
Call: C<star_discrepancy_1d(points, work)>. Inputs:  C<points>: array reference; the points on a line; from 1 up. Each number is from 0 to 1.  C<work>: array reference; a scratch list of floats. It has at least as many places as C<points>.
Returns: Scalar number; updates C<work>. The star discrepancy, a number without a unit, from 0 to 1. Errors: C<InvalidInput>: C<points> is empty, or a coordinate is not from 0 to 1, or C<work> is too short. The lists stay as they were.

    my $points = [ 0.2, 0.5, 0.9 ]; printf "%.6f\n", star_discrepancy_1d( $points, [ 0, 0, 0 ] );

=head2 star_discrepancy_1d_f32

Single-precision form of L</star_discrepancy_1d>. Call: C<star_discrepancy_1d_f32(points, work)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.2, 0.5, 0.9 ]; printf "%.6f\n", star_discrepancy_1d_f32( $points, [ 0, 0, 0 ] );

=head2 star_discrepancy_2d

Gives the star discrepancy of points on a plane. This is the discrepancy itself, not its square. Use it for a check of two-dimensional points.
Call: C<star_discrepancy_2d(points, work)>. Inputs:  C<points>: array reference; the points as pairs C<x; y>, one pair after another. Its length is even and not 0. Each number is from 0 to 1.  C<work>: array reference; a scratch list of floats. Its length is at least the length of C<points>.
Returns: Scalar number; updates C<work>. The star discrepancy, a number without a unit, from 0 to 1. Errors: C<InvalidInput>: C<points> is empty or has an odd length, or a coordinate is not from 0 to 1, or C<work> is too short. The lists stay as they were. C<LengthMismatch>: an array has the wrong length.

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", star_discrepancy_2d( $points, [ 0, 0, 0, 0 ] );

=head2 star_discrepancy_2d_f32

Single-precision form of L</star_discrepancy_2d>. Call: C<star_discrepancy_2d_f32(points, work)>. It has the same inputs, limits, return type and errors. Example:

    my $points = [ 0.25, 0.75, 0.75, 0.25 ]; printf "%.6f\n", star_discrepancy_2d_f32( $points, [ 0, 0, 0, 0 ] );

=head2 mix64

Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.
Call: C<mix64(x)>. Inputs:  C<x>: integer; any whole number from 0 to 18446744073709551615.
Returns: Unsigned integer. A whole number from 0 to 18446744073709551615. The same input always gives the same result. Errors: No numerical input errors.

    print mix64(1), "\n";

=head2 dimension_seed

Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.
Call: C<dimension_seed(seed, j)>. Inputs:  C<seed>: integer; the main key; any whole number from 0 to 18446744073709551615.  C<j>: integer; the place of the dimension; counted from 0. Any whole number that fits the type C<usize>.
Returns: Unsigned integer. A whole number from 0 to 18446744073709551615. Errors: No numerical input errors.

    print dimension_seed( 42, 3 ), "\n";

=head2 lattice_point

Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.
Call: C<lattice_point(n, n_points, generator, out)>. Inputs:  C<n>: integer; index of the point; any whole number from 0 to 18446744073709551615. The points repeat after C<n_points> points.  C<n_points>: integer; the count of points in the rule; a whole number from 1 to 18446744073709551615.  C<generator>: array reference; the generating vector; a list of whole numbers. Its length must equal the length of C<out>.  C<out>: array reference; the list that receives the point. It must not be empty.
Returns: No value; updates C<out>. One number for each dimension, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<n_points> is 0, or C<out> is empty, or C<generator> and C<out> differ in length. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; lattice_point( 3, 8, [ 1, 3 ], $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 lattice_point_f32

Single-precision form of L</lattice_point>. Call: C<lattice_point_f32(n, n_points, generator, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 2 ]; lattice_point_f32( 3, 8, [ 1, 3 ], $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 korobov_generator

Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.
Call: C<korobov_generator(a, n_points, out)>. Inputs:  C<a>: integer; the base number; a whole number from 0 to 18446744073709551615.  C<n_points>: integer; the count of points in the rule; a whole number from 1 to 18446744073709551615.  C<out>: array reference of whole numbers; the list that receives the vector. Its length is the dimension.
Returns: No value; updates C<out>. The list holds 1, C<a>, C<a> squared and on, each as the remainder of a division by C<n_points>. Each number is from 0 up to, but not including, C<n_points>. Errors: C<InvalidInput>: C<n_points> is 0. The list stays as it was.

    my $out = [ (0) x 4 ]; korobov_generator( 3, 8, $out ); print join( q{ }, @{$out} ), "\n";

=head2 shifted_lattice_point

Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.
Call: C<shifted_lattice_point(n, n_points, generator, shift, out)>. Inputs:  C<n>: integer; index of the point; any whole number from 0 to 18446744073709551615.  C<n_points>: integer; the count of points in the rule; a whole number from 1 to 18446744073709551615.  C<generator>: array reference; the generating vector; a list of whole numbers. Its length must equal the length of C<out>.  C<shift>: array reference; the shifts; a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of C<out>.  C<out>: array reference; the list that receives the point. It must not be empty.
Returns: No value; updates C<out>. One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point. Errors: C<InvalidInput>: C<n_points> is 0, or C<out> is empty, or a shift is not a finite number from 0 up to, but not including, 1, or C<generator> or C<shift> differs in length from C<out>. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; shifted_lattice_point( 3, 8, [ 1, 3 ], [ 0.5, 0.25 ], $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 shifted_lattice_point_f32

Single-precision form of L</shifted_lattice_point>. Call: C<shifted_lattice_point_f32(n, n_points, generator, shift, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 2 ]; shifted_lattice_point_f32( 3, 8, [ 1, 3 ], [ 0.5, 0.25 ], $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 cbc_generator

Finds a good generating vector for a lattice rule, one number at a time. Use it when you need a lattice rule that fits your weights.
Call: C<cbc_generator(n_points, weights, out, work)>. Inputs:  C<n_points>: integer; the count of points of the lattice; a whole number from 2 to 1048576 (2 to the power 20).  C<weights>: array reference; one number for each dimension; from 1 to 1000 numbers. Each is finite and not below 0. A larger weight makes that dimension more important.  C<out>: array reference of whole numbers; the list that receives the generating vector. It has the same length as C<weights>.  C<work>: array reference; a scratch list of floats. Its length is C<n_points>.
Returns: Scalar criterion; updates C<out> and C<work>. C<out> holds the generating vector. The first number is 1. The function also gives the error measure of the lattice (a number without a unit). A smaller value is better. Errors: C<InvalidInput>: C<n_points> is below 2 or above 1048576, or there are no weights, or more than 1000, or a weight is below 0 or not finite, or C<out> and C<work> have a wrong length. The lists stay as they were. C<LengthMismatch>: an array has the wrong length.

    my $out  = [ 0, 0 ]; my $work = [ (0) x 16 ]; my $criterion = cbc_generator( 16, [ 1, 1 ], $out, $work ); print "@{$out} ", sprintf( q{%.6f}, $criterion ), "\n";

=head2 cbc_generator_f32

Single-precision form of L</cbc_generator>. Call: C<cbc_generator_f32(n_points, weights, out, work)>. It has the same inputs, limits, return type and errors. Example:

    my $out  = [ 0, 0 ]; my $work = [ (0) x 16 ]; my $criterion = cbc_generator_f32( 16, [ 1, 1 ], $out, $work ); print "@{$out} ", sprintf( q{%.6f}, $criterion ), "\n";

=head2 lattice_criterion

Tells how good a generating vector is for a lattice rule. Use it to compare two vectors.
Call: C<lattice_criterion(n_points, generator, weights)>. Inputs:  C<n_points>: integer; the count of points of the lattice; a whole number from 2 to 1048576.  C<generator>: array reference; the generating vector; from 1 to 1000 whole numbers from 0 to 18446744073709551615.  C<weights>: array reference; one number for each dimension. Each is finite and not below 0. Its length is the length of C<generator>.
Returns: Scalar number. The squared error measure of the lattice, a number without a unit. A smaller value is better. Errors: C<InvalidInput>: C<n_points> is below 2 or above 1048576, or C<generator> is empty or longer than 1000, or a weight is below 0 or not finite, or the lengths differ. C<LengthMismatch>: an array has the wrong length.

    printf "%.6f\n", lattice_criterion( 16, [ 1, 7 ], [ 1, 1 ] );

=head2 lattice_criterion_f32

Single-precision form of L</lattice_criterion>. Call: C<lattice_criterion_f32(n_points, generator, weights)>. It has the same inputs, limits, return type and errors. Example:

    printf "%.6f\n", lattice_criterion_f32( 16, [ 1, 7 ], [ 1, 1 ] );

=head2 embedded_lattice_point

Fills one point of a lattice sequence that you can extend by doubling the count of points. Use it when you do not know the final count of points.
Call: C<embedded_lattice_point(i, m_max, generator, out)>. Inputs:  C<i>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<m_max>: integer; the power of 2 that sets the largest count of points; a whole number from 1 to 63.  C<generator>: array reference; the generating vector; one whole number for each place of C<out>.  C<out>: array reference; the list that receives the point. It is not empty and has the same length as C<generator>.
Returns: No value; updates C<out>. One float for each place of C<out>, each from 0 up to, but not including, 1. The points repeat after 2 to the power C<m_max>. Errors: C<InvalidInput>: C<m_max> is not from 1 to 63, or C<out> is empty, or C<generator> and C<out> have different lengths. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; embedded_lattice_point( 3, 4, [ 1, 7 ], $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 embedded_lattice_point_f32

Single-precision form of L</embedded_lattice_point>. Call: C<embedded_lattice_point_f32(i, m_max, generator, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 2 ]; embedded_lattice_point_f32( 3, 4, [ 1, 7 ], $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 embedded_lattice_point_u64

Fills one point of the extensible lattice sequence as whole numbers. Use it when you want the exact numerators.
Call: C<embedded_lattice_point_u64(i, m_max, generator, out)>. Inputs:  C<i>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<m_max>: integer; the power of 2 that sets the largest count of points; a whole number from 1 to 63.  C<generator>: array reference; the generating vector; one whole number for each place of C<out>.  C<out>: array reference of whole numbers; the list that receives the point. It is not empty and has the same length as C<generator>.
Returns: No value; updates C<out>. One whole number for each place of C<out>. Each stands for C<x> divided by 2 to the power C<m_max>. Errors: C<InvalidInput>: C<m_max> is not from 1 to 63, or C<out> is empty, or C<generator> and C<out> have different lengths. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; embedded_lattice_point_u64( 3, 4, [ 1, 7 ], $out ); print join( q{ }, @{$out} ), "\n";

=head2 owen_scramble_u64

Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.
Call: C<owen_scramble_u64(x, seed)>. Inputs:  C<x>: integer; a fixed-point number; any whole number from 0 to 18446744073709551615.  C<seed>: integer; the key; any whole number from 0 to 18446744073709551615.
Returns: Unsigned integer. A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed. Errors: No numerical input errors.

    print owen_scramble_u64( 2**63, 42 ), "\n";

=head2 owen_van_der_corput

Gives the point of index C<n> of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.
Call: C<owen_van_der_corput(n, seed)>. Inputs:  C<n>: integer; index; a whole number from 0 to 18446744073709551615.  C<seed>: integer; the key; any whole number from 0 to 18446744073709551615.
Returns: Scalar number. A float from 0 up to, but not including, 1. Errors: No numerical input errors.

    printf "%.6f\n", owen_van_der_corput( 5, 42 );

=head2 owen_van_der_corput_f32

Single-precision form of L</owen_van_der_corput>. Call: C<owen_van_der_corput_f32(n, seed)>. It has the same inputs, limits, return type and errors. Example:

    printf "%.6f\n", owen_van_der_corput_f32( 5, 42 );

=head2 radical_inverse_exact

Gives the same mirrored-digit number as C<radical_inverse>, but as an exact fraction. Use it when a rounding error is not allowed.
Call: C<radical_inverse_exact(n, base)>. Inputs:  C<n>: integer; index; a whole number from 0 to 18446744073709551615.  C<base>: integer; the base of the digits; a whole number from 2 to 4294967295.
Returns: Fraction record. A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives C<(0, 1)>. The pair is not always in lowest terms. Errors: C<InvalidInput>: C<base> is below 2.

    my $fraction = radical_inverse_exact( 6, 3 ); print join( q{ }, $fraction->num_lo, $fraction->num_hi, $fraction->den_lo, $fraction->den_hi ), "\n";

=head2 radical_inverse

Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.
Call: C<radical_inverse(n, base)>. Inputs:  C<n>: integer; index; a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).  C<base>: integer; the base of the digits; a whole number from 2 to 4294967295.
Returns: Scalar number. A float from 0 up to, but not including, 1. Index 0 gives 0. Errors: C<InvalidInput>: C<base> is below 2.

    printf "%.6f\n", radical_inverse( 6, 2 );

=head2 radical_inverse_f32

Single-precision form of L</radical_inverse>. Call: C<radical_inverse_f32(n, base)>. It has the same inputs, limits, return type and errors. Example:

    printf "%.6f\n", radical_inverse_f32( 6, 2 );

=head2 van_der_corput

Gives the point of index C<n> of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.
Call: C<van_der_corput(n)>. Inputs:  C<n>: integer; index; a whole number from 0 to 18446744073709551615.
Returns: Scalar number. A float from 0 up to, but not including, 1. Errors: No numerical input errors.

    printf "%.6f\n", van_der_corput(6);

=head2 van_der_corput_f32

Single-precision form of L</van_der_corput>. Call: C<van_der_corput_f32(n)>. It has the same inputs, limits, return type and errors. Example:

    printf "%.6f\n", van_der_corput_f32(6);

=head2 unit_from_u64

Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.
Call: C<unit_from_u64(x)>. Inputs:  C<x>: integer; a fixed-point number; a whole number from 0 to 18446744073709551615. It stands for C<x> divided by 2 to the power 64.
Returns: Scalar number. A float from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5. Errors: No numerical input errors.

    printf "%.6f\n", unit_from_u64( 2**63 );

=head2 unit_from_u64_f32

Single-precision form of L</unit_from_u64>. Call: C<unit_from_u64_f32(x)>. It has the same inputs, limits, return type and errors. Example:

    printf "%.6f\n", unit_from_u64_f32( 2**63 );

=head2 nth_prime

Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.
Call: C<nth_prime(j)>. Inputs:  C<j>: integer; place in the list; counted from 0, a whole number from 0 to 999.
Returns: Unsigned integer. A prime number. Place 0 gives 2 and place 999 gives 7919. Errors: C<InvalidInput>: C<j> is 1000 or more.

    print nth_prime(3), "\n";

=head2 halton_point

Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.
Call: C<halton_point(n, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is the dimension; from 1 to 1000.
Returns: No value; updates C<out>. The list holds one number for each dimension, each from 0 up to, but not including, 1. Number C<j> uses the prime at place C<j> as its base. Point 0 is all zeros. Errors: C<InvalidInput>: The length of C<out> is 0 or above 1000. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 3 ]; halton_point( 5, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 halton_point_f32

Single-precision form of L</halton_point>. Call: C<halton_point_f32(n, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 3 ]; halton_point_f32( 5, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 hammersley_point

Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.
Call: C<hammersley_point(i, n_points, out)>. Inputs:  C<i>: integer; index of the point; a whole number below C<n_points>.  C<n_points>: integer; the total count of points in the set; a whole number from 1 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is the dimension; from 1 to 1000.
Returns: No value; updates C<out>. The first number is C<i> divided by C<n_points>. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1. Errors: C<InvalidInput>: The length of C<out> is 0 or above 1000, or C<n_points> is 0, or C<i> is not below C<n_points>. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 3 ]; hammersley_point( 3, 8, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 hammersley_point_f32

Single-precision form of L</hammersley_point>. Call: C<hammersley_point_f32(i, n_points, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 3 ]; hammersley_point_f32( 3, 8, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 halton_points

Fills many Halton points at one time. Use it when you need a block of points in a row.
Call: C<halton_points(start, dim, out)>. Inputs:  C<start>: integer; index of the first point; a whole number. The index of the last point must not pass 18446744073709551615.  C<dim>: integer; the count of numbers in one point; from 1 to 1000.  C<out>: array reference; the list that receives the points; one point after another. Its length must be a multiple of C<dim>. It can be empty.
Returns: No value; updates C<out>. The list holds the points of index C<start>, C<start + 1> and on. Each number is from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<dim> is 0 or above 1000, or the length of C<out> is not a multiple of C<dim>, or the last index passes 18446744073709551615. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 6 ]; halton_points( 2, 2, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 halton_points_f32

Single-precision form of L</halton_points>. Call: C<halton_points_f32(start, dim, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 6 ]; halton_points_f32( 2, 2, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 scrambled_radical_inverse

Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.
Call: C<scrambled_radical_inverse(n, base, seed)>. Inputs:  C<n>: integer; index; a whole number from 0 to 18446744073709551615.  C<base>: integer; a prime number from 2 to 7919. It must be one of the first 1000 primes.  C<seed>: integer; the key; any whole number from 0 to 18446744073709551615.
Returns: Scalar number. A float from 0 up to, but not including, 1. Index 0 does not always give 0. Errors: C<InvalidInput>: C<base> is not one of the first 1000 primes.

    printf "%.6f\n", scrambled_radical_inverse( 5, 3, 42 );

=head2 scrambled_radical_inverse_f32

Single-precision form of L</scrambled_radical_inverse>. Call: C<scrambled_radical_inverse_f32(n, base, seed)>. It has the same inputs, limits, return type and errors. Example:

    printf "%.6f\n", scrambled_radical_inverse_f32( 5, 3, 42 );

=head2 scrambled_halton_point

Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.
Call: C<scrambled_halton_point(n, seed, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<seed>: integer; the key; any whole number from 0 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is the dimension; from 1 to 1000.
Returns: No value; updates C<out>. One float for each dimension, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: The length of C<out> is 0 or above 1000. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; scrambled_halton_point( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 scrambled_halton_point_f32

Single-precision form of L</scrambled_halton_point>. Call: C<scrambled_halton_point_f32(n, seed, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 2 ]; scrambled_halton_point_f32( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 leaped_halton_point

Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.
Call: C<leaped_halton_point(n, leap, out)>. Inputs:  C<n>: integer; index of the point; a whole number. The product of C<n> and C<leap> must not pass 18446744073709551615.  C<leap>: integer; the step; a whole number from 1 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is the dimension; from 1 to 1000.
Returns: No value; updates C<out>. The Halton point at index C<n> times C<leap>. Each number is from 0 up to, but not including, 1. Errors: C<InvalidInput>: The length of C<out> is 0 or above 1000, or C<leap> is 0, or C<n> times C<leap> is too large. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; leaped_halton_point( 5, 3, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 leaped_halton_point_f32

Single-precision form of L</leaped_halton_point>. Call: C<leaped_halton_point_f32(n, leap, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 2 ]; leaped_halton_point_f32( 5, 3, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 permuted_radical_inverse

Gives the mirrored-digit number of an index in a prime base, after a full shuffle of the digits by a seed. Use it when a simple scramble is not enough.
Call: C<permuted_radical_inverse(n, base, seed)>. Inputs:  C<n>: integer; index; a whole number from 0 to 18446744073709551615.  C<base>: integer; a prime base. It must be one of the first 54 primes (2 to 251).  C<seed>: integer; the key of the shuffle; a whole number from 0 to 18446744073709551615.
Returns: Scalar number. A float from 0 up to, but not including, 1. The leading zero digits of the index are shuffled too. Errors: C<InvalidInput>: C<base> is not one of the first 54 primes.

    printf "%.6f\n", permuted_radical_inverse( 5, 3, 42 );

=head2 permuted_radical_inverse_f32

Single-precision form of L</permuted_radical_inverse>. Call: C<permuted_radical_inverse_f32(n, base, seed)>. It has the same inputs, limits, return type and errors. Example:

    printf "%.6f\n", permuted_radical_inverse_f32( 5, 3, 42 );

=head2 permuted_halton_point

Fills one Halton point where each number has its own full digit shuffle. Use it when you want a strongly scrambled Halton point.
Call: C<permuted_halton_point(n, seed, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<seed>: integer; the key of the shuffle; a whole number from 0 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is from 1 to 54.
Returns: No value; updates C<out>. One float for each place of C<out>, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<out> is empty or longer than 54. The list stays as it was.

    my $out = [ (0) x 2 ]; permuted_halton_point( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 permuted_halton_point_f32

Single-precision form of L</permuted_halton_point>. Call: C<permuted_halton_point_f32(n, seed, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 2 ]; permuted_halton_point_f32( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 owen_sobol_point

Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.
Call: C<owen_sobol_point(n, seed, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<seed>: integer; the key; any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.  C<out>: array reference; the list that receives the point. Its length is the dimension; from 1 to 1000.
Returns: No value; updates C<out>. One float for each dimension, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: The length of C<out> is 0 or above 1000. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 3 ]; owen_sobol_point( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 owen_sobol_point_f32

Single-precision form of L</owen_sobol_point>. Call: C<owen_sobol_point_f32(n, seed, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 3 ]; owen_sobol_point_f32( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 digital_shift_sobol_point

Fills one Sobol point with a random digital shift. Use it to make many different but equally even Sobol sets.
Call: C<digital_shift_sobol_point(n, seed, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<seed>: integer; the key of the shift; a whole number from 0 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is from 1 to 1000.
Returns: No value; updates C<out>. One float for each place of C<out>, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<out> is empty or longer than 1000. The list stays as it was.

    my $out = [ (0) x 3 ]; digital_shift_sobol_point( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 digital_shift_sobol_point_f32

Single-precision form of L</digital_shift_sobol_point>. Call: C<digital_shift_sobol_point_f32(n, seed, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 3 ]; digital_shift_sobol_point_f32( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 lms_sobol_point_u64

Fills one scrambled Sobol point as fixed-point whole numbers. Use it for a linear matrix scramble with exact bits.
Call: C<lms_sobol_point_u64(n, seed, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<seed>: integer; the key of the scramble; a whole number from 0 to 18446744073709551615.  C<out>: array reference of whole numbers; the list that receives the point. Its length is from 1 to 1000.
Returns: No value; updates C<out>. One whole number for each place of C<out>. Each stands for C<x> divided by 2 to the power 64. Errors: C<InvalidInput>: C<out> is empty or longer than 1000. The list stays as it was.

    my $out = [ (0) x 3 ]; lms_sobol_point_u64( 5, 42, $out ); print join( q{ }, @{$out} ), "\n";

=head2 lms_sobol_point

Fills one scrambled Sobol point as floats. Use it for a linear matrix scramble.
Call: C<lms_sobol_point(n, seed, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<seed>: integer; the key of the scramble; a whole number from 0 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is from 1 to 1000.
Returns: No value; updates C<out>. One float for each place of C<out>, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<out> is empty or longer than 1000. The list stays as it was.

    my $out = [ (0) x 3 ]; lms_sobol_point( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 lms_sobol_point_f32

Single-precision form of L</lms_sobol_point>. Call: C<lms_sobol_point_f32(n, seed, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 3 ]; lms_sobol_point_f32( 5, 42, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 sobol_point_u64

Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.
Call: C<sobol_point_u64(n, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<out>: array reference of whole numbers; the list that receives the point. Its length is the dimension; from 1 to 1000.
Returns: No value; updates C<out>. One whole number for each dimension. Each stands for C<x> divided by 2 to the power 64. Point 0 is all zeros. Errors: C<InvalidInput>: The length of C<out> is 0 or above 1000. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 3 ]; sobol_point_u64( 5, $out ); print join( q{ }, @{$out} ), "\n";

=head2 sobol_point

Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.
Call: C<sobol_point(n, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is the dimension; from 1 to 1000.
Returns: No value; updates C<out>. One float for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions. Errors: C<InvalidInput>: The length of C<out> is 0 or above 1000. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 3 ]; sobol_point( 5, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 sobol_point_f32

Single-precision form of L</sobol_point>. Call: C<sobol_point_f32(n, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 3 ]; sobol_point_f32( 5, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 interlaced_sobol_point_u64

Fills one interlaced Sobol point as fixed-point whole numbers. Use it for higher-order integration rules.
Call: C<interlaced_sobol_point_u64(n, alpha, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<alpha>: integer; the interlacing factor; a whole number from 1 to 4.  C<out>: array reference of whole numbers; the list that receives the point. It is not empty; and its length times C<alpha> is at most 1000.
Returns: No value; updates C<out>. One whole number for each place of C<out>. Each stands for C<x> divided by 2 to the power 64. With C<alpha> 1 the result is the same as C<sobol_point_u64>. Errors: C<InvalidInput>: C<alpha> is not from 1 to 4, or C<out> is empty, or its length times C<alpha> is above 1000. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; interlaced_sobol_point_u64( 5, 2, $out ); print join( q{ }, @{$out} ), "\n";

=head2 interlaced_sobol_point

Fills one interlaced Sobol point as floats. Use it for higher-order integration rules.
Call: C<interlaced_sobol_point(n, alpha, out)>. Inputs:  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<alpha>: integer; the interlacing factor; a whole number from 1 to 4.  C<out>: array reference; the list that receives the point. It is not empty; and its length times C<alpha> is at most 1000.
Returns: No value; updates C<out>. One float for each place of C<out>, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<alpha> is not from 1 to 4, or C<out> is empty, or its length times C<alpha> is above 1000. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $out = [ (0) x 2 ]; interlaced_sobol_point( 5, 2, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 interlaced_sobol_point_f32

Single-precision form of L</interlaced_sobol_point>. Call: C<interlaced_sobol_point_f32(n, alpha, out)>. It has the same inputs, limits, return type and errors. Example:

    my $out = [ (0) x 2 ]; interlaced_sobol_point_f32( 5, 2, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 sobol_point_u64_with

Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.
Call: C<sobol_point_u64_with(table, n, out)>. Inputs:  C<table>: Table object; a table from C<sobol_table_init>.  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<out>: array reference of whole numbers; the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point.
Returns: No value; updates C<out>. One whole number for each place of C<out>. Each stands for C<x> divided by 2 to the power 64. Errors: C<InvalidInput>: C<out> is empty or longer than the active dimension of the table. The list stays as it was.

    my $table = sobol_table_init(3); my $out = [ (0) x 2 ]; sobol_point_u64_with( $table, 6, $out ); print join( q{ }, @{$out} ), "\n";

=head2 sobol_point_with

Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.
Call: C<sobol_point_with(table, n, out)>. Inputs:  C<table>: Table object; a table from C<sobol_table_init>.  C<n>: integer; index of the point; a whole number from 0 to 18446744073709551615.  C<out>: array reference; the list that receives the point. Its length is from 1 to the active dimension of the table.
Returns: No value; updates C<out>. One float for each place of C<out>, each from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<out> is empty or longer than the active dimension of the table. The list stays as it was.

    my $table = sobol_table_init(3); my $out = [ (0) x 3 ]; sobol_point_with( $table, 5, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 sobol_point_with_f32

Single-precision form of L</sobol_point_with>. Call: C<sobol_point_with_f32(table, n, out)>. It has the same inputs, limits, return type and errors. Example:

    my $table = sobol_table_init(3); my $out = [ (0) x 3 ]; sobol_point_with_f32( $table, 5, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 sobol_points_with

Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.
Call: C<sobol_points_with(table, start, count, out)>. Inputs:  C<table>: Table object; a table from C<sobol_table_init>.  C<start>: integer; index of the first point; a whole number. The index of the last point must not pass 18446744073709551615.  C<count>: integer; how many points to make; a whole number.  C<out>: array reference; the list that receives the points; one point after another. Its length must be C<count> times the active dimension of the table.
Returns: No value; updates C<out>. The points of index C<start>, C<start + 1> and on. Each number is from 0 up to, but not including, 1. Errors: C<InvalidInput>: C<count> times the dimension is too large, or the length of C<out> is wrong, or the last index passes 18446744073709551615. The list stays as it was. C<LengthMismatch>: an array has the wrong length.

    my $table = sobol_table_init(3); my $out = [ (0) x 6 ]; sobol_points_with( $table, 0, 2, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 sobol_points_with_f32

Single-precision form of L</sobol_points_with>. Call: C<sobol_points_with_f32(table, start, count, out)>. It has the same inputs, limits, return type and errors. Example:

    my $table = sobol_table_init(3); my $out = [ (0) x 6 ]; sobol_points_with_f32( $table, 0, 2, $out ); print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";

=head2 sobol_table_init

Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.
Call: C<sobol_table_init(dim)>. Inputs:  C<dim>: integer; the count of active dimensions; a whole number from 1 to 64.
Returns: Owned Table record. A table that holds the direction numbers for C<dim> dimensions. You own the table. It needs no extra memory from the system. Errors: C<InvalidInput>: C<dim> is 0, or above 64.

    my $table = sobol_table_init(3); my $out = [ 0, 0, 0 ]; sobol_point_u64_with( $table, 5, $out ); print "@{$out}\n";

=head1 ERRORS

Nonzero C status throws an object in one of these classes:

=over 4

=item C<Math::RiceMath::Qmc::Error::InvalidInput>

An input fails its domain rule, such as a base below 2 or a nonfinite coordinate.

=item C<Math::RiceMath::Qmc::Error::LengthMismatch>

An array length does not match the required length.

=item C<Math::RiceMath::Qmc::Error::NullPointer>

The C boundary received a null pointer where a value was required.
The Perl wrapper supplies its own buffers for normal calls.

=item C<Math::RiceMath::Qmc::Error::Panic>

The C boundary caught a Rust panic.

=item C<Math::RiceMath::Qmc::Error::UnknownError>

The C library reported an unknown error kind.

=item C<Math::RiceMath::Qmc::Error::LibraryNotFound>

The loader could not find the native library. Its message names C<RICEMATH_QMC_LIB>,
the repository default path and the prebuilt release page.
This class has a C<message> hash field. Its numerical detail accessors return C<undef>.

=back

All classes inherit from L<Math::RiceMath::Qmc::Error> and stringify to their message.
For C errors, the read-only accessors C<status>, C<kind>, C<kind_name>, C<field>,
C<reason> and C<position> identify the failure. C<status> is the full C status.
C<kind> is its low byte. C<kind_name> is C<invalid_input>, C<length_mismatch>,
C<null_pointer>, C<panic> or C<unknown_error>.
C<field> preserves the core argument name. C<position> is the zero-based C argument
position, or C<undef> when absent. It can differ from the Perl argument position.
C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> return values
only when the C detail marks them as set. Otherwise they return C<undef>.
Each call owns a separate detail record. The library stores no error state.

    my $ok = eval { radical_inverse(5, 1); 1 };
    my $error = $@;
    if (!$ok && ref $error && $error->isa('Math::RiceMath::Qmc::Error::InvalidInput')) {
        printf "%s: %s\n", $error->field, $error->reason;
    }

A wrong argument count or an array argument that is not an array reference causes
a plain Perl exception from the binding. FFI loading or symbol errors can also
raise Perl exceptions. Use C<eval> to catch errors.

=head1 NUMBER TYPES AND ACCURACY

Inputs and scalar results are plain Perl numbers. Full-range indices, seeds and
generating vectors require a Perl with 64-bit integers. Their range is 0 through
18446744073709551615. Do not convert large integers to floats before a call.
Use an exact integer or a decimal integer string that Perl can convert exactly.
A string does not restore bits already lost in a float. Counts and coordinate
indices must also fit the platform's C<size_t> type.

Functions without C<_f32> compute floating results in double precision.
Functions with C<_f32> compute in single precision and return a Perl number that
holds that value. Point results truncate the exact fraction to the largest value
of the selected type that does not exceed it. Coordinates stay in C<[0, 1)>.
Discrepancies accept finite coordinates in C<[0, 1]>.
Names ending in C<_squared> return the square. Star discrepancy functions return
the discrepancy itself. Floating discrepancy sums can have rounding error.

Fixed-point outputs represent C<x / 2^64>, except C<embedded_lattice_point_u64>,
which represents C<x / 2^m_max>. The Fraction record has C<num_lo>, C<num_hi>,
C<den_lo> and C<den_hi> accessors. Reconstruct each integer as C<lo + 2^64 * hi>
with exact integer arithmetic. The fraction need not be reduced.
The owned Table record from C<sobol_table_init> must be passed unchanged to the
C<_with> functions. Reuse it across calls.

Point and integer reference comparisons agree bit for bit. Discrepancies were
compared with separate reference programs using decimal values with 50 digits.
The report covers 27980 rows for 43 function-and-type pairs. Its largest error is
147.8 units of machine epsilon times the value's scale, for double-precision
wrap-around discrepancy. This describes tested rows only. It is not an error
bound for other inputs. Perl tests compare C library results with Rust results.
The Rust core allocates no memory. The Perl binding allocates its buffers.

=head1 SEE ALSO

L<Math::RiceMath::Qmc::Error>, L<Math::RiceMath::Qmc::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-qmc/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-qmc/issues>.
Read the module page at L<https://metacpan.org/pod/Math::RiceMath::Qmc>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
L<https://justanyone.com> is the author's home page.

=cut
