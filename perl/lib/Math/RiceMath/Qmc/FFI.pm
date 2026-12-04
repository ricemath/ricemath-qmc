## no critic (Modules::ProhibitMultiplePackages) -- C records share this internal loader file.
package Math::RiceMath::Qmc::FFI;

package Math::RiceMath::Qmc::FFI::Detail;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;

sub initialize {
    return record_layout_1(
        qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
            double expected_value double found_value string(32) field string(128) reason)
    );
}

package Math::RiceMath::Qmc::FFI::Fraction;
use FFI::Platypus::Record;

sub initialize {
    return record_layout_1(qw(uint64 num_lo uint64 num_hi uint64 den_lo uint64 den_hi));
}

package Math::RiceMath::Qmc::FFI;
use Carp qw(croak);
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename        qw(dirname);
use File::Spec;
use Math::RiceMath::Qmc::Error;
my $ffi;

sub library {
    my $root = dirname(
        dirname( dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) ) ) );
    my $default = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_qmc_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_QMC_LIB} // $default;
    Math::RiceMath::Qmc::Error->library_not_found(
        "C library missing: RICEMATH_QMC_LIB ($path); repository default ($default)")
        if !-f $path;
    my $library = FFI::Platypus->new( api => 2 );
    $library->lib($path);
    Math::RiceMath::Qmc::FFI::Detail::initialize();
    Math::RiceMath::Qmc::FFI::Fraction::initialize();
    $library->type( 'record(Math::RiceMath::Qmc::FFI::Detail)*' => 'detail' );
    return $library;
}
my %types = ( u => 'uint64', z => 'size_t', b => 'uint32', f => 'double' );
my %pack  = ( u => 'Q', f => 'd' );

sub binding {
    my ( $class, $cname, $signature, $result, $single ) = @_;
    my @tokens = split /[ ]/xms, $signature;
    my %native = ( %types, f => $single ? 'float' : 'double' );
    my @abi;
    for my $token (@tokens) {
        my ( $name, $type ) = split /:/xms, $token;
        push @abi, $type =~ /\[\]/xms ? ( 'opaque', 'size_t' ) : $native{$type};
    }
    push @abi, 'opaque' if $result ne 'void';
    my $function;
    return sub {
        $ffi      //= library();
        $function //= $ffi->function( $cname => [ @abi, 'detail' ] => 'sint32' );
        return invoke( $function, \@tokens, $result, $single, @_ );
    };
}

sub invoke {
    my ( $function, $tokens, $result, $single, @args ) = @_;
    croak 'Wrong argument count' if @args != @{$tokens};
    my ( @abi, @buffers, @copies );
    my %format = ( %pack, f => $single ? 'f' : 'd' );
    for my $index ( 0 .. $#args ) {
        my ( $name, $type ) = split /:/xms, $tokens->[$index];
        if ( $type !~ /\[\]/xms ) { push @abi, $args[$index]; next; }
        my $array = $args[$index];
        croak "$name must be an array reference" if ref $array ne 'ARRAY';
        my $fmt = $format{ substr $type, 0, 1 };
        push @buffers, pack "$fmt*", @{$array} ? @{$array} : (0);
        my ($pointer) = scalar_to_buffer( $buffers[-1] );
        push @abi, $pointer, scalar @{$array};
        push @copies, [ $array, $#buffers, $fmt ] if $name eq 'out' || $name eq 'work';
    }
    my $output = pack $format{ $result eq 'u' ? 'u' : 'f' }, 0;
    if ( $result ne 'void' ) { my ($pointer) = scalar_to_buffer($output); push @abi, $pointer; }
    my $detail = Math::RiceMath::Qmc::FFI::Detail->new;
    my $status = $function->call( @abi, $detail );
    Math::RiceMath::Qmc::Error->throw($detail) if $status;
    for my $copy (@copies) {
        my ( $array, $index, $fmt ) = @{$copy};
        @{$array} = unpack "$fmt*", substr $buffers[$index], 0,
            scalar( @{$array} ) * length( pack $fmt, 0 );
    }
    return if $result eq 'void';
    return unpack $format{$result}, $output;
}
1;
__END__
=head1 NAME

Math::RiceMath::Qmc::FFI - Internal C ABI loader and records

=head1 DESCRIPTION

Loads RICEMATH_QMC_LIB, or the repository target/release shared library.
Detail and Fraction records follow the C header. binding creates a wrapper;
invoke owns buffers and a separate error detail for each call.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.
=cut
