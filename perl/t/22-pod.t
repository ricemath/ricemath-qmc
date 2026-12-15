package main;
use 5.020;
use strict;
use warnings;
use autodie;
use File::Find qw(find);
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use Pod::Checker;
use Test2::V0;
use lib "$Bin/../lib";
use Math::RiceMath::Qmc;

my $dist = File::Spec->rel2abs( File::Spec->catdir( $Bin, q{..} ) );
my $lib  = File::Spec->catdir( $dist, 'lib' );
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub {
            push @modules, $File::Find::name if -f && /[.]pm \z/xms;
            return;
        },
    },
    $lib
);
ok( @modules > 0, 'Given lib, when scanned, then modules exist' );
for my $file ( sort @modules ) {
    my $messages = q{};
    open my $diagnostics, '>', \$messages;
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $file, $diagnostics );
    close $diagnostics;
    is( $checker->num_errors,   0, "Given $file, when POD is checked, then there are no errors" );
    is( $checker->num_warnings, 0, "Given $file, when POD is checked, then there are no warnings" );
    diag($messages) if $checker->num_errors || $checker->num_warnings;
}

open my $module, '<', File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Qmc.pm' );
my $source = do { local $/ = undef; <$module> };
close $module;
my ($pod) = $source =~ / ^ __END__ \n (.*) \z/xms;
$pod //= q{};
my @sections = $pod =~ / ^ =head1 [ ] ([^\n]+) $/xmsg;
is( \@sections,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE'
    ],
    'Given the main POD, when headings are read, then all 13 sections occur in order'
);
like( $pod, qr{https://justanyone[.]com}xms, 'The POD links to the author home page' );
my %entries = $pod =~ / ^ =head2 [ ] (\w+) \n (.*?) (?= ^ =head[12] [ ] | ^ =cut | \z )/xmsg;

for my $name (@Math::RiceMath::Qmc::EXPORT_OK) {
    like( $entries{$name} // q{},
        qr/\S/xms, "Given exports, when POD coverage is checked, then $name has documentation" );
}
my ($synopsis) = $pod =~ / ^ =head1 [ ] SYNOPSIS \n (.*?) (?= ^ =head1 [ ] | \z )/xms;
$synopsis //= q{};
my $code = join q{}, $synopsis =~ / ^ ([ \t]+ \S [^\n]* \n) /xmsg;
like( $code, qr/use [ ] strict;/xms,   'The SYNOPSIS enables strict' );
like( $code, qr/use [ ] warnings;/xms, 'The SYNOPSIS enables warnings' );
unlike(
    $code,
    qr/\$ (?: Math::RiceMath::Qmc:: )? VERSION/xms,
    'The SYNOPSIS demonstrates calculations rather than printing VERSION'
);
my @calls = grep { $code =~ /\b \Q$_\E \s* \(/xms } @Math::RiceMath::Qmc::EXPORT_OK;
ok( @calls >= 2, 'The SYNOPSIS calls representative public functions' );

my $library = eval { Math::RiceMath::Qmc::FFI::find_library() };
my $error   = $@;
SKIP: {
    if (   !defined $library
        && !$ENV{RICEMATH_QMC_LIB}
        && ref $error
        && $error->isa('Math::RiceMath::Qmc::Error::LibraryNotFound') )
    {
        skip 'No native library is installed on this machine', 2;
    }
    local $ENV{RICEMATH_QMC_LIB} = $ENV{RICEMATH_QMC_LIB} // $library;
    my ( $script, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$script} $code;
    close $script;
    open my $child, '-|', $^X, "-I$lib", $path;
    my $output  = do { local $/ = undef; <$child> };
    my $success = eval { close $child };
    ok( $success, 'Given a native library, when the extracted SYNOPSIS runs, then it exits zero' );
    like( $output // q{}, qr/\S/xms, 'The SYNOPSIS prints calculation results' );
}
my $changes_path = File::Spec->catfile( $dist, 'Changes' );
ok( -f $changes_path, 'Given the distribution, when checked, then Changes exists' );
if ( -f $changes_path ) {
    open my $changes_file, '<', $changes_path;
    my $changes = do { local $/ = undef; <$changes_file> };
    close $changes_file;
    ( my $version = $Math::RiceMath::Qmc::VERSION ) =~ s/\A v//xms;
    like( $changes, qr/\b v? \Q$version\E \b/xms, 'Changes names the current module version' );
}
done_testing();
1;
