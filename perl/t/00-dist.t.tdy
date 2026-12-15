package main;

use 5.020;
use strict;
use warnings;
use autodie;

use ExtUtils::Manifest qw(maniread);
use File::Find         qw(find);
use File::Spec;
use FindBin qw($Bin);
use version ();

# Load at runtime so the syntax gate also works without the optional test dependency.
require Test2::V0;
Test2::V0->import();

my $dist     = File::Spec->catdir( $Bin, q{..} );
my $manifest = File::Spec->catfile( $dist, 'MANIFEST' );

# Files that Makefile.PL, make and make dist generate in an unpacked tarball.
my $metadata  = qr{ (?: META [.] (?: yml | json ) | MYMETA [.] .* ) }xms;
my $build     = qr{ (?: Makefile (?: [.] old )? | pm_to_blib | blib / .* ) }xms;
my $generated = qr{ \A (?: $metadata | $build ) \z }xms;
ok( -f $manifest, 'Given the dist, when inspected, then MANIFEST exists' );

my @listed;
if ( -f $manifest ) {
    @listed = grep { $_ !~ $generated } keys %{ maniread($manifest) };
}
my @actual;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $relative = File::Spec->abs2rel( $File::Find::name, $dist );
            return if $relative =~ $generated;
            push @actual, $relative;
        },
    },
    $dist
);
is(
    [ sort @listed ],
    [ sort @actual ],
    'Given dist files, when compared, then MANIFEST lists exactly every file'
);
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ),
        "MANIFEST entry exists: $file" );
}

my $loaded = eval { require Math::RiceMath::Qmc; 1 };
ok( $loaded, 'Given the module, when required, then it loads' );
my $cargo_path = File::Spec->catfile( $dist, q{..}, 'Cargo.toml' );
if ( -f $cargo_path ) {
    open my $cargo, '<', $cargo_path;
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo;
    ok( defined $version, 'Cargo package version exists' );
    if ($loaded) {
        ( my $perl_version = $Math::RiceMath::Qmc::VERSION ) =~ s/\A v//xms;
        is( $perl_version, $version,
            'Given Cargo.toml, when compared, then the Perl version matches' );
    }
}
ok( version::is_strict($Math::RiceMath::Qmc::VERSION),
    'Given the module version, when checked, then it is a strict CPAN version'
);

my $root = File::Spec->catdir( $dist, q{..} );
my $workflow_path =
  File::Spec->catfile( $root, '.github', 'workflows', 'cpan.yml' );
if ( -e File::Spec->catfile( $root, '.git' ) ) {
    ok( -f $workflow_path,
        'Given the repository, when inspected, then the CPAN workflow exists' );
    if ( -f $workflow_path ) {
        open my $workflow_file, '<', $workflow_path;
        my $workflow = do { local $/ = undef; <$workflow_file> };
        close $workflow_file;
        for my $check (
            [ qr/ ^ \s+ - \s+ " v \* " \s* $ /xms,      'v* tag trigger' ],
            [ qr/ ^ \s+ - \s+ " perl-v \* " \s* $ /xms, 'perl-v* tag trigger' ],
            [ qr/ ^ [ ]{2} workflow_dispatch: \s* $ /xms, 'manual trigger' ],
            [
                qr/ ^ [ ]{4} environment: \s+ cpan \s* $ /xms,
                'cpan environment'
            ],
            [
                qr/fastapi\.metacpan\.org\/v1\/release/xms,
                'MetaCPAN duplicate check'
            ],
            [
                qr/ ^ [ ]{4} if: .*? github[.]event_name \s* == \s* 'push' .*?
                startsWith \( \s* github[.]ref , \s* 'refs\/tags\/v' \s* \) .*?
                startsWith \( \s* github[.]ref , \s* 'refs\/tags\/perl-v' \s* \) /xms,
                'tag pushes only'
            ],
            [ qr/ ^ [ ]{8} run: \s+ cpan-upload \b /xms, 'cpan-upload step' ],
          )
        {
            like( $workflow, $check->[0],
                "Given the workflow, when read, then $check->[1] is configured"
            );
        }
    }
}
done_testing();

1;
