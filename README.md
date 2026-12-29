<p align="center"><img src="site/img/logo.svg" alt="" width="88" height="88"></p>
<h1 align="center">ZapZap Lite</h1>
<p align="center"><strong>O zap com a sua cara.</strong><br>Um app leve e não oficial pra usar o WhatsApp no PC, com jeitinho brasileiro.</p>
<p align="center"><a href="https://odavyyy.github.io/zapzap-lite/"><strong>Ver a página e testar o visual</strong></a></p>

![Conversa no ZapZap Lite, no modo escuro, com calçadão no fundo](site/img/conversa.webp)

> [!WARNING]
> **Em fase de testes e não oficial.** Este app não tem ligação com o WhatsApp nem com a Meta.
> O WhatsApp diz que usar apps não oficiais [viola os termos dele](https://faq.whatsapp.com/1217634902127718),
> e a sua conta pode ser suspensa. Use por sua conta e risco, e de preferência comece com um número secundário.

## O que ele faz

- **Fica com a sua cara:** cinco cores, modo claro e escuro, calçadão, cobogó, zigue-zague ou a sua foto no fundo
- **Reação rápida:** o joinha à mão, e dois cliques na mensagem já reagem
- **Status silenciados** guardados numa pasta que você abre se quiser
- **Foto vira figurinha** com o botão direito
- **Desfazer envio:** opcional, o texto espera 5 segundos antes de sair
- **Avisos por conversa:** som, texto escondido e, no grupo, só quando marcarem você
- **Zito**, o mascote, que dá pra desligar

**O que ele não faz:** envio em massa, robô, resposta automática, mostrar mensagem apagada ou burlar foto de visualização única.

## Baixar

O download para Windows ainda não foi liberado. Quem programa já pode montar o app a partir do código.
A versão web que conecta no WhatsApp ainda não existe: a página mostra só uma prévia do visual.

## Montar no Windows

Precisa de Rust, do Visual Studio Build Tools com C++, CMake e Git Bash. Dentro da pasta do projeto:

```sh
. scripts/lite/env.sh
cargo run --features demo -- --demo     # conversas de mentira, sem conta
cargo build --release --locked          # app final em target/release
```

Só o Windows foi testado. As pastas `docs/` e `packaging/` ainda são as do ZapFast.

## Privacidade

Não temos servidor: o app fala direto com o WhatsApp. Alguns recursos falam com outros sites quando você usa:
prévia de link (o site do link), GIFs (GIPHY) e pacotes de figurinhas do Signal (Signal).

## Licença e créditos

[MIT](LICENSE). Feito em cima do [ZapFast](https://github.com/crmne/zapfast), de Carmine Paolino, com a
biblioteca [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust). WhatsApp é marca da WhatsApp LLC.

Problemas do ZapZap Lite vão nas [Issues daqui](https://github.com/odavyyy/zapzap-lite/issues), não nas do ZapFast.

Feito por [Davy](https://github.com/odavyyy).
