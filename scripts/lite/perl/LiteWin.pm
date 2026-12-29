package LiteWin;
# Faz o Perl do Git (Cygwin) mostrar caminhos do Windows, como o OpenSSL pede
# para montar com o compilador da Microsoft.
use strict;
use warnings;
use Cwd ();
use File::Glob ();
use File::Spec::Win32 ();
BEGIN {
    no strict 'refs';
    no warnings 'redefine';
    for my $name (qw(cwd getcwd fastcwd fastgetcwd abs_path realpath fast_abs_path)) {
        my $old = \&{"Cwd::$name"};
        *{"Cwd::$name"} = sub {
            my $path = $old->(@_);
            $path =~ s{^(?:/cygdrive)?/([A-Za-z])(?=/|$)}{\U$1\E:} if defined $path;
            return $path;
        };
    }
    # Para o Cygwin a barra invertida e escape; numa busca vira barra comum.
    for my $name (qw(bsd_glob csh_glob glob)) {
        next unless defined &{"File::Glob::$name"};
        my $old = \&{"File::Glob::$name"};
        *{"File::Glob::$name"} = sub {
            my ($pattern, @rest) = @_;
            $pattern =~ tr{\\}{/} if defined $pattern;
            return $old->($pattern, @rest);
        };
    }
    # O PATH daqui usa dois-pontos; o File::Spec de Windows espera ponto e virgula.
    *{'File::Spec::Win32::path'} = sub {
        return map { my $d = $_; $d =~ s{^/([A-Za-z])(?=/|$)}{\U$1\E:}; $d } split /:/, $ENV{PATH};
    };
    $^O = 'MSWin32';
}
1;
