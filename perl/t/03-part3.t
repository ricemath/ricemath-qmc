package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use JSON::PP qw(decode_json);
use Math::RiceMath::Qmc;

# Expected bits in DATA come from one run of the Rust core, not the C ABI.
my @cases = map { decode_json($_) } <DATA>;
my $table = Math::RiceMath::Qmc::sobol_table_init(3);
for my $case (@cases) {
    my ( $name, $args, $kind, $expected ) = @{$case};
    $args->[0] = $table if $name =~ /_with/xms;
    my $value = Math::RiceMath::Qmc->can($name)->( @{$args} );
    my $format = $kind =~ /int/xms ? 'Q>' : $name =~ /_f32 \z/xms ? 'f>' : 'd>';
    my @values = $kind =~ /\A vec/xms ? @{ $args->[-1] } : ($value);
    @values = map { $value->$_() } qw(num_lo num_hi den_lo den_hi) if $kind eq 'fraction';
    $format = 'Q>' if $kind eq 'fraction';
    my $actual = unpack 'H*', pack "$format*", @values;
    is( $actual, $expected, "Given valid inputs, when $name runs, then Rust bits match" );
}
for my $case (
    [ 'radical_inverse', [ 1, 1 ], 1, 'base', 'must be at least 2' ],
    [ 'nth_prime', [1000], 0, 'j', 'must be below MAX_DIMENSION' ],
    [ 'leaped_halton_point', [ 1, 0, [9] ], 1, 'leap', 'must be at least 1' ],
    [ 'owen_sobol_point', [ 1, 7, [] ], 2, 'out', 'must be 1 to the maximum dimension' ],
    [ 'interlaced_sobol_point', [ 1, 0, [9] ], 1, 'alpha', 'the interlacing factor must be 1 to 4' ],
    )
{
    my ( $name, $args, $position, $field, $reason ) = @{$case};
    my $error = dies { Math::RiceMath::Qmc->can($name)->( @{$args} ) };
    isa_ok( $error, ['Math::RiceMath::Qmc::Error::InvalidInput'] );
    is( [ map { $error->$_() } qw(status kind kind_name position field reason) ],
        [ 1 + 256 * ( $position + 1 ), 1, 'invalid_input', $position, $field, $reason ],
        "Given invalid input, when $name runs, then C details survive" );
    is( [ map { $error->$_() } qw(expected found index expected_value found_value) ],
        [ (undef) x 5 ], 'Unset C detail fields stay undefined' );
}
my $out = [9];
my $error = dies { Math::RiceMath::Qmc::sobol_points_with( $table, 1, 2, $out ) };
isa_ok( $error, ['Math::RiceMath::Qmc::Error::LengthMismatch'] );
is( [ map { $error->$_() } qw(position field reason expected found) ],
    [ 3, 'out', q{}, 6, 1 ], 'Batch length detail' );
is( $out, [9], 'Errors preserve the caller output' );
Math::RiceMath::Qmc::sobol_points_with( $table, 18446744073709551615, 0, [] );
pass('Given zero count at the last index, when a batch runs, then it succeeds');
open my $pod, '<', 'perl/lib/Math/RiceMath/Qmc.pm';
my $text = do { local $/ = undef; <$pod> };
close $pod;
for my $name (@Math::RiceMath::Qmc::EXPORT_OK) {
    like( $text, qr/\b \Q$name\E \(/xms, "POD for $name" );
}
done_testing();
1;

__DATA__
