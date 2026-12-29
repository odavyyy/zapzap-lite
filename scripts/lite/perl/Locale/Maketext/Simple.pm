package Locale::Maketext::Simple;
# O Perl do Git vem sem este modulo. O OpenSSL so usa a funcao loc() para
# montar mensagens de erro, entao basta trocar %1, %2... pelos valores.
use strict;
sub import {
    no strict 'refs';
    *{ caller() . '::loc' } = sub {
        my ($text, @args) = @_;
        $text =~ s/%(\d+)/$args[$1 - 1] \/\/ ''/ge;
        return $text;
    };
}
1;
