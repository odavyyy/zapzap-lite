# Prepara o Git Bash para montar o app no Windows.
export PATH="$HOME/.cargo/bin:/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin:$PATH"
# O OpenSSL precisa de um Perl de Windows. Usa o do Git com um pequeno ajuste.
export OPENSSL_SRC_PERL="$(cygpath -w "$(pwd)/scripts/lite/perl/perl.cmd")"
export PERL="$OPENSSL_SRC_PERL"
