package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use lib 'perl/t/lib';
use Replay;

my $path = $ENV{RICEMATH_QMC_RESULTS};
BAIL_OUT('RICEMATH_QMC_RESULTS must name the Rust fixture results file') if !$path;
my $names = Replay::names();
is( [ sort @{$names} ], Replay::catalog(), 'Replay table covers the wire catalog' );
open my $stream, '<', $path;
my ( $count, $differences ) = ( 0, 0 );
my ( $end,   $first );
my %seen;

while ( my $line = <$stream> ) {
    BAIL_OUT('Data after END') if defined $end;
    if ( $line =~ /\A END ([0-9]+) \n? \z/xms ) { $end = 0 + $1; next; }
    my $row = Replay::decode( $line, $names );
    $first //= $row;
    $count++;
    $seen{ $row->{name} }++;
    my $difference = Replay::difference($row);
    if ( defined $difference ) {
        $differences++;
        note($difference) if $differences <= 10;
    }
}
close $stream;
note("Perl replay: $count R lines, $differences differences");
is( $differences, 0,
    'Given Rust records, when public Perl subs run, then status, bits and field match' );
ok( $count > 0, 'At least one R line replayed' );
is( $count,              $end, 'Given the file, when counted, then the R count equals END' );
is( [ sort keys %seen ], [ sort @{$names} ], 'Every function has a replay line' );
if ($first) {
    for my $change ( [ result => '-' ], [ status => 1 ], [ field => 'changed' ] ) {
        my %changed = ( %{$first}, $change->[0] => $change->[1] );
        ok( defined Replay::difference( \%changed ), "Comparison rejects changed $change->[0]" );
    }
}
done_testing();
1;
