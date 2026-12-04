package Math::RiceMath::Qmc;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Qmc::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    ['weighted_l2_star_discrepancy_squared', 'rm_qmc_weighted_l2_star_discrepancy_squared', 'points:f[] dim:z weights:f[]', 'f'],
    ['weighted_centered_discrepancy_squared', 'rm_qmc_weighted_centered_discrepancy_squared', 'points:f[] dim:z weights:f[]', 'f'],
    ['symmetric_discrepancy_squared', 'rm_qmc_symmetric_discrepancy_squared', 'points:f[] dim:z', 'f'],
    ['unanchored_discrepancy_squared', 'rm_qmc_unanchored_discrepancy_squared', 'points:f[] dim:z', 'f'],
    ['l2_star_discrepancy_squared', 'rm_qmc_l2_star_discrepancy_squared', 'points:f[] dim:z', 'f'],
    ['centered_discrepancy_squared', 'rm_qmc_centered_discrepancy_squared', 'points:f[] dim:z', 'f'],
    ['wrap_around_discrepancy_squared', 'rm_qmc_wrap_around_discrepancy_squared', 'points:f[] dim:z', 'f'],
    ['mixture_discrepancy_squared', 'rm_qmc_mixture_discrepancy_squared', 'points:f[] dim:z', 'f'],
    ['star_discrepancy_1d', 'rm_qmc_star_discrepancy_1d', 'points:f[] work:f[]', 'f'],
    ['star_discrepancy_2d', 'rm_qmc_star_discrepancy_2d', 'points:f[] work:f[]', 'f'],
    ['mix64', 'rm_qmc_mix64', 'x:u', 'u'],
    ['dimension_seed', 'rm_qmc_dimension_seed', 'seed:u j:z', 'u'],
    ['lattice_point', 'rm_qmc_lattice_point', 'n:u n_points:u generator:u[] out:f[]', 'void'],
    ['korobov_generator', 'rm_qmc_korobov_generator', 'a:u n_points:u out:u[]', 'void'],
    ['shifted_lattice_point', 'rm_qmc_shifted_lattice_point', 'n:u n_points:u generator:u[] shift:f[] out:f[]', 'void'],
    ['cbc_generator', 'rm_qmc_cbc_generator', 'n_points:u weights:f[] out:u[] work:f[]', 'f'],
    ['lattice_criterion', 'rm_qmc_lattice_criterion', 'n_points:u generator:u[] weights:f[]', 'f'],
    ['embedded_lattice_point', 'rm_qmc_embedded_lattice_point', 'i:u m_max:b generator:u[] out:f[]', 'void'],
    ['embedded_lattice_point_u64', 'rm_qmc_embedded_lattice_point_u64', 'i:u m_max:b generator:u[] out:u[]', 'void'],
    ['owen_scramble_u64', 'rm_qmc_owen_scramble_u64', 'x:u seed:u', 'u'],
    ['owen_van_der_corput', 'rm_qmc_owen_van_der_corput', 'n:u seed:u', 'f'],
 );
for my $row (@functions) {
    my ($name, $cname, $args, $result) = @{$row};
    for my $suffix (q{}, ($args =~ /f|:/xms && ($args =~ /f/xms || $result eq 'f') ? '_f32' : ())) {
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install public subs from the ABI table.
        no strict 'refs';
        *{$public} = Math::RiceMath::Qmc::FFI->bind($cname . $suffix, $args, $result, length $suffix);
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Qmc - Quasi-Monte Carlo functions through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Qmc qw(lattice_point);
    my $point = [0, 0];
    lattice_point(1, 7, [1, 3], $point);

=head1 DESCRIPTION

Slices are array references. Functions update out and work on success. Point and
integer generator functions return no value; CBC returns its criterion. Other
functions return a scalar. Floating functions use double precision unless their
name ends in _f32. Discrepancy points are row-major coordinates in [0, 1].

=head1 FUNCTIONS

=over 4

=item weighted_l2_star_discrepancy_squared(points, dim, weights)

=item weighted_l2_star_discrepancy_squared_f32(points, dim, weights)

Returns a scalar.

=item weighted_centered_discrepancy_squared(points, dim, weights)

=item weighted_centered_discrepancy_squared_f32(points, dim, weights)

Returns a scalar.

=item symmetric_discrepancy_squared(points, dim)

=item symmetric_discrepancy_squared_f32(points, dim)

Returns a scalar.

=item unanchored_discrepancy_squared(points, dim)

=item unanchored_discrepancy_squared_f32(points, dim)

Returns a scalar.

=item l2_star_discrepancy_squared(points, dim)

=item l2_star_discrepancy_squared_f32(points, dim)

Returns a scalar.

=item centered_discrepancy_squared(points, dim)

=item centered_discrepancy_squared_f32(points, dim)

Returns a scalar.

=item wrap_around_discrepancy_squared(points, dim)

=item wrap_around_discrepancy_squared_f32(points, dim)

Returns a scalar.

=item mixture_discrepancy_squared(points, dim)

=item mixture_discrepancy_squared_f32(points, dim)

Returns a scalar.

=item star_discrepancy_1d(points, work)

=item star_discrepancy_1d_f32(points, work)

Returns a scalar.

=item star_discrepancy_2d(points, work)

=item star_discrepancy_2d_f32(points, work)

Returns a scalar.

=item mix64(x)

Returns a scalar.

=item dimension_seed(seed, j)

Returns a scalar.

=item lattice_point(n, n_points, generator, out)

=item lattice_point_f32(n, n_points, generator, out)

Returns no value and fills out.

=item korobov_generator(a, n_points, out)

Returns no value and fills out.

=item shifted_lattice_point(n, n_points, generator, shift, out)

=item shifted_lattice_point_f32(n, n_points, generator, shift, out)

Returns no value and fills out.

=item cbc_generator(n_points, weights, out, work)

=item cbc_generator_f32(n_points, weights, out, work)

Returns a scalar.

=item lattice_criterion(n_points, generator, weights)

=item lattice_criterion_f32(n_points, generator, weights)

Returns a scalar.

=item embedded_lattice_point(i, m_max, generator, out)

=item embedded_lattice_point_f32(i, m_max, generator, out)

Returns no value and fills out.

=item embedded_lattice_point_u64(i, m_max, generator, out)

Returns no value and fills out.

=item owen_scramble_u64(x, seed)

Returns a scalar.

=item owen_van_der_corput(n, seed)

=item owen_van_der_corput_f32(n, seed)

Returns a scalar.

=back

=head1 ERRORS

Nonzero C status throws a Math::RiceMath::Qmc::Error subclass: InvalidInput,
LengthMismatch, NullPointer, Panic or UnknownError. Each call owns its detail.
See L<Math::RiceMath::Qmc::Error> for accessors. Missing libraries throw
LibraryNotFound, naming RICEMATH_QMC_LIB and the repository default location.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.
=cut
