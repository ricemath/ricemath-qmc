package main;

use 5.020;
use strict;
use warnings;
use autodie;

use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);

# Load at runtime so the syntax gate also works without the optional test dependency.
require Test2::V0;
Test2::V0->import();

my $dist     = File::Spec->catdir( $Bin, q{..} );
my $manifest = File::Spec->catfile( $dist, 'MANIFEST' );
ok( -f $manifest, 'Given the dist, when inspected, then MANIFEST exists' );

my @listed;
if ( -f $manifest ) {
    open my $handle, '<', $manifest;
    while ( my $line = <$handle> ) {
        chomp $line;
        push @listed, $line;
    }
    close $handle;
}
my @actual;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @actual, File::Spec->abs2rel( $File::Find::name, $dist );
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
open my $cargo, '<', File::Spec->catfile( $dist, q{..}, 'Cargo.toml' );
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
    is( $Math::RiceMath::Qmc::VERSION, $version,
        'Given Cargo.toml, when compared, then the Perl version matches' );
}
done_testing();

1;
