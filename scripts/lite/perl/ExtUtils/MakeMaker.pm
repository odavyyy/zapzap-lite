package ExtUtils::MakeMaker;
# Falta no Perl do Git. O OpenSSL so precisa saber se um programa existe.
package MM;
use strict;
sub maybe_command {
    my ($self, $file) = @_;
    for my $ext ('', '.exe', '.cmd', '.bat', '.com') {
        return "$file$ext" if -f "$file$ext";
    }
    return;
}
1;
