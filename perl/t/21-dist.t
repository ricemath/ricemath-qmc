package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Config;
use Cwd qw(getcwd);
use File::Copy qw(copy);
use File::Find qw(find);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Qmc;

my $make = $Config{make} || 'make';
my @candidates = map { File::Spec->catfile( $_, $make ) } File::Spec->path();
if ( !grep { -f $_ && -x _ } @candidates ) {
    skip_all('make is missing; distribution checks need make');
}
my $original = getcwd();
my $dist = File::Spec->rel2abs( File::Spec->catdir( $Bin, q{..} ) );
my $temp = tempdir( CLEANUP => 1 );
my $copy_root = File::Spec->catdir( $temp, 'perl' );
find(
    {   no_chdir => 1,
        wanted => sub {
            my $relative = File::Spec->abs2rel( $File::Find::name, $dist );
            my $target = File::Spec->catfile( $copy_root, $relative );
            if ( -d $File::Find::name ) { make_path($target); }
            elsif ( -f $File::Find::name ) { copy( $File::Find::name, $target ); }
            return;
        },
    },
    $dist
);
my $ran = eval {
    chdir $copy_root;
    for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
        open my $child, '-|', @{$command};
        my $output = do { local $/ = undef; <$child> };
        my $success = close $child;
        ok( $success, 'Given a temporary dist copy, when ' . join( q{ }, @{$command} ) . ' runs, then it succeeds' );
        diag($output) if !$success;
    }
    my $archive = File::Spec->catfile( $copy_root,
        'Math-RiceMath-Qmc-' . $Math::RiceMath::Qmc::VERSION . '.tar.gz' );
    ok( -s $archive, 'Given make dist, when complete, then a nonempty tarball exists in the temporary copy' );
    1;
};
my $error = $@;
chdir $original;
ok( $ran, 'Given distribution commands, when complete, then the working directory is restored' );
diag($error) if !$ran;
done_testing();
1;
