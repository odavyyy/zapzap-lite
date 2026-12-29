package Pod::Usage;
# Falta no Perl do Git. So mostraria a tela de ajuda do OpenSSL.
use strict;
use Exporter 'import';
our @EXPORT = ('pod2usage');
sub pod2usage { die "ajuda do OpenSSL indisponivel\n" }
1;
