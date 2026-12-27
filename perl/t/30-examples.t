package main;
use 5.020;
use strict;
use warnings;
use autodie;
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use Test2::V0;

# Each Perl example of docs/perl.md that has an output block is written to a
# file exactly as it appears on the page, then run alone with perl in a new
# process. The test adds no line to the example.
if ( !-e File::Spec->catfile( $Bin, q{..}, q{..}, '.git' ) ) {
    skip_all('repository checkout required');
}
my $root     = File::Spec->catdir( $Bin, q{..}, q{..} );
my $doc_path = File::Spec->catfile( $root, 'docs', 'perl.md' );
if ( !-f $doc_path ) {
    skip_all('the Perl guide is missing');
}

open my $doc_file, '<', $doc_path;
my @lines = <$doc_file>;
close $doc_file;
chomp @lines;

# Removes the indent of the fence from one line of an example.
sub unindent {
    my ( $line, $indent ) = @_;
    $line =~ s/ \A \Q$indent\E //xms;
    return $line;
}

# Returns the index of the closing fence that follows an opening fence.
sub closing_fence {
    my ( $lines_ref, $start, $indent ) = @_;
    my $end = $start + 1;
    $end++ while $end < @{$lines_ref} && $lines_ref->[$end] ne $indent . q{```};
    return $end;
}

my $dir   = tempdir( CLEANUP => 1 );
my $count = 0;
my $index = 0;
while ( $index < @lines ) {
    my ($indent) = $lines[$index] =~ / \A ( \s* ) ```perl \s* \z /xms;
    if ( !defined $indent ) {
        $index++;
        next;
    }
    my $closing = closing_fence( \@lines, $index, $indent );
    my @code    = map { unindent( $_, $indent ) } @lines[ $index + 1 .. $closing - 1 ];
    my $next    = $closing + 1;
    $next++
        while $next < @lines
        && ( $lines[$next] =~ / \A \s* \z /xms || $lines[$next] =~ / \A \s* <!-- /xms );
    my $has_output = $next < @lines && $lines[$next] =~ / \A \s* ```text \s* \z /xms;
    $index = $closing + 1;
    next if !$has_output;

    my $output_start = $next + 1;
    my $output_end   = closing_fence( \@lines, $next, $indent );
    my @expected     = map { unindent( $_, $indent ) } @lines[ $output_start .. $output_end - 1 ];

    $count++;
    my $file = File::Spec->catfile( $dir, "example_$count.pl" );
    open my $out, '>', $file;
    print {$out} join( "\n", @code ), "\n";
    close $out;

    open my $child, '-|', $^X, "-I$root/perl/lib", $file;
    my $actual  = do { local $/ = undef; <$child> };
    my $success = do {
        no autodie qw(close);
        close $child;
    };
    my $expected_text = join( "\n", @expected ) . "\n";
    subtest "Given the example $count, when run alone, then it prints its output" => sub {
        ok( $success, 'it exits successfully' );
        is( $actual, $expected_text, 'its output equals the output block of the page' );
    };
}
ok( $count > 0, 'Given the guide, when read, then examples with an output block are found' );
done_testing();
1;
