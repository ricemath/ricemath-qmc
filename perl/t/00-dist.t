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
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $relative = File::Spec->abs2rel( $File::Find::name, $dist );
            return if $relative =~ $generated;
            push @actual, $relative;
        },
    },
    $dist
);
is( [ sort @listed ],
    [ sort @actual ],
    'Given dist files, when compared, then MANIFEST lists exactly every file'
);
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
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
    'Given the module version, when checked, then it is a strict CPAN version' );

my $root          = File::Spec->catdir( $dist, q{..} );
my $workflow_path = File::Spec->catfile( $root, '.github', 'workflows', 'cpan.yml' );
if ( -e File::Spec->catfile( $root, '.git' ) ) {
    ok( -f $workflow_path, 'Given the repository, when inspected, then the CPAN workflow exists' );
    if ( -f $workflow_path ) {
        open my $workflow_file, '<', $workflow_path;
        my $workflow = do { local $/ = undef; <$workflow_file> };
        close $workflow_file;
        like(
            $workflow,
            qr/ ^ \s+ - \s+ " v \* " \s* $ /xms,
            'Given the workflow, when read, then v* tags trigger it'
        );
        like(
            $workflow,
            qr/ ^ \s+ - \s+ " perl-v \* " \s* $ /xms,
            'Given the workflow, when read, then perl-v* tags trigger it'
        );
        like(
            $workflow,
            qr/ ^ [ ]{2} workflow_dispatch: \s* $ /xms,
            'Given the workflow, when read, then manual runs are enabled'
        );
        like(
            $workflow,
            qr/ ^ [ ]{4} environment: \s+ cpan \s* $ /xms,
            'Given the publish job, when read, then it uses the cpan environment'
        );
        like(
            $workflow,
            qr/fastapi\.metacpan\.org\/v1\/release/xms,
            'Given the publish job, when read, then it checks MetaCPAN for duplicates'
        );
        my $push_guard = qr/ github[.]event_name \s* == \s* 'push' /xms;
        my $version_tag_guard
            = qr/ startsWith \( \s* github[.]ref , \s* 'refs\/tags\/v' \s* \) /xms;
        my $perl_tag_guard
            = qr/ startsWith \( \s* github[.]ref , \s* 'refs\/tags\/perl-v' \s* \) /xms;
        like(
            $workflow,
            qr/ ^ [ ]{4} if: .*? $push_guard .*? $version_tag_guard .*? $perl_tag_guard /xms,
            'Given the publish job, when read, then it only runs for tag pushes'
        );
        like(
            $workflow,
            qr/ ^ [ ]{8} run: \s+ cpan-upload \b /xms,
            'Given the upload step, when read, then it runs cpan-upload'
        );
    }
}
else {
    skip( 'repository workflow checks are outside the CPAN archive', 8 );
}
done_testing();

1;
