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
    my $value  = Math::RiceMath::Qmc->can($name)->( @{$args} );
    my $format = $kind =~ /int/xms    ? 'Q>' : $name =~ /_f32 \z/xms ? 'f>' : 'd>';
    my @values = $kind =~ /\A vec/xms ? @{ $args->[-1] } : ($value);
    @values = map { $value->$_() } qw(num_lo num_hi den_lo den_hi) if $kind eq 'fraction';
    $format = 'Q>'                                                 if $kind eq 'fraction';
    my $actual = unpack 'H*', pack "$format*", @values;
    is( $actual, $expected, "Given valid inputs, when $name runs, then Rust bits match" );
}
for my $case (
    [ 'radical_inverse',     [ 1, 1 ],      1, 'base', 'must be at least 2' ],
    [ 'nth_prime',           [1000],        0, 'j',    'must be below MAX_DIMENSION' ],
    [ 'leaped_halton_point', [ 1, 0, [9] ], 1, 'leap', 'must be at least 1' ],
    [   'owen_sobol_point', [ 1, 7, [] ],
        2, 'out', 'the length (the dimension) must be 1 to the maximum dimension'
    ],
    [   'interlaced_sobol_point', [ 1, 0, [9] ], 1, 'alpha',
        'the interlacing factor must be 1 to 4'
    ],
    )
{
    my ( $name, $args, $position, $field, $reason ) = @{$case};
    my $error = dies { Math::RiceMath::Qmc->can($name)->( @{$args} ) };
    isa_ok( $error, ['Math::RiceMath::Qmc::Error::InvalidInput'] );
    is( [ map { $error->$_() } qw(status kind kind_name position field reason) ],
        [ 1 + 256 * ( $position + 1 ), 1, 'invalid_input', $position, $field, $reason ],
        "Given invalid input, when $name runs, then C details survive"
    );
    is( [ map { $error->$_() } qw(expected found index expected_value found_value) ],
        [ (undef) x 5 ],
        'Unset C detail fields stay undefined'
    );
}
my $out   = [9];
my $error = dies { Math::RiceMath::Qmc::sobol_points_with( $table, 1, 2, $out ) };
isa_ok( $error, ['Math::RiceMath::Qmc::Error::LengthMismatch'] );
is( [ map { $error->$_() } qw(position field reason expected found) ],
    [ 3, 'out', q{}, 6, 1 ],
    'Batch length detail'
);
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
["radical_inverse_exact", [0, 3], "fraction","0000000000000000000000000000000000000000000000010000000000000000"]
["radical_inverse_exact", [18446744073709551615, 3], "fraction","9fd42f30c8b3719f0000000000000000fa2a1cf67b5fb8630000000000000001"]
["radical_inverse", [0, 3], "float","0000000000000000"]
["radical_inverse", [18446744073709551615, 3], "float","3fd4357cd4b25591"]
["radical_inverse_f32", [0, 3], "float","00000000"]
["radical_inverse_f32", [18446744073709551615, 3], "float","3ea1abe6"]
["van_der_corput", [0], "float","0000000000000000"]
["van_der_corput", [18446744073709551615], "float","3fefffffffffffff"]
["van_der_corput_f32", [0], "float","00000000"]
["van_der_corput_f32", [18446744073709551615], "float","3f7fffff"]
["unit_from_u64", [0], "float","0000000000000000"]
["unit_from_u64", [18446744073709551615], "float","3fefffffffffffff"]
["unit_from_u64_f32", [0], "float","00000000"]
["unit_from_u64_f32", [18446744073709551615], "float","3f7fffff"]
["nth_prime", [0], "int","0000000000000002"]
["nth_prime", [999], "int","0000000000001eef"]
["halton_point", [1, [0, 0, 0]], "vecfloat","3fe00000000000003fd55555555555553fc9999999999999"]
["halton_point", [18446744073709551615, [0, 0, 0]], "vecfloat","3fefffffffffffff3fd4357cd4b255913fc3f548142c28b0"]
["halton_point_f32", [1, [0, 0, 0]], "vecfloat","3f0000003eaaaaaa3e4ccccc"]
["halton_point_f32", [18446744073709551615, [0, 0, 0]], "vecfloat","3f7fffff3ea1abe63e1faa40"]
["scrambled_radical_inverse", [0, 3, 7], "float","3fed1494ed1a1872"]
["scrambled_radical_inverse", [18446744073709551615, 3, 18446744073709551615], "float","3fd205e7c28d964f"]
["scrambled_radical_inverse_f32", [0, 3, 7], "float","3f68a4a7"]
["scrambled_radical_inverse_f32", [18446744073709551615, 3, 18446744073709551615], "float","3e902f3e"]
["scrambled_halton_point", [1, 7, [0, 0, 0]], "vecfloat","3febd637c5e2a1073feff3d9e301a1cb3fd24bc6569f7393"]
["scrambled_halton_point", [18446744073709551615, 18446744073709551615, [0, 0, 0]], "vecfloat","3fd8b2ed76e2272f3feede1f796c29e43fe699ef23d7b9bb"]
["scrambled_halton_point_f32", [1, 7, [0, 0, 0]], "vecfloat","3f5eb1be3f7f9ecf3e925e32"]
["scrambled_halton_point_f32", [18446744073709551615, 18446744073709551615, [0, 0, 0]], "vecfloat","3ec5976b3f76f0fb3f34cf79"]
["leaped_halton_point", [1, 7, [0, 0, 0]], "vecfloat","3fec0000000000003fe1c71c71c71c713fdc28f5c28f5c28"]
