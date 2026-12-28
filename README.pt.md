<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo-light.png">
    <img alt="RustKicket" src="docs/images/logo-dark.png" width="200">
  </picture>
</h1>

**Um cliente desktop para Kick no Windows: leve, rápido e que respeita a sua privacidade.**

[English](README.md) · [Türkçe](README.tr.md) · [Español](README.es.md) · **Português** · [Русский](README.ru.md) · [العربية](README.ar.md)

![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Linguagem](https://img.shields.io/badge/linguagem-Rust-B7410E?logo=rust)
![Licença](https://img.shields.io/badge/licen%C3%A7a-MIT-green)
![Telemetria](https://img.shields.io/badge/telemetria-nenhuma-brightgreen)

[Recursos](#recursos) · [Capturas](#capturas-de-tela) · [Instalação](#instalação) · [Opções de conta](#opções-de-conta-opcional) ·
[Privacidade e segurança](#privacidade-e-segurança) · [Compilar](#compilar-a-partir-do-código-fonte)

</div>

https://github.com/user-attachments/assets/5e5dd6bb-17c6-4648-be42-80ede45722f1

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/showcase-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/showcase-light.png">
  <img alt="RustKicket: um cliente desktop para Kick leve, rápido e que respeita a sua privacidade. Sem conta, sem telemetria, 100% Rust, código aberto." src="docs/images/showcase-dark.png" width="100%">
</picture>

> [!NOTE]
> O RustKicket é um projeto independente. Não é um produto oficial do Kick e não tem vínculo com o Kick.

## Por que o RustKicket?

- **Não precisa de conta.** Abra uma live e assista. Criar conta, entrar ou configurar qualquer coisa nunca é obrigatório.
- **Leve.** Escrito inteiramente em Rust; nenhum motor de navegador roda dentro do app principal. O uso de memória costuma ficar entre 130 e 170 MB e geralmente abaixo de 200 MB, dependendo da qualidade da live e do seu computador.
- **Sem anúncios e sem telemetria.** O app só se comunica com os servidores do Kick (e com o GitHub para as atualizações), e cada execução dos testes verifica isso automaticamente.
- **Sua senha nunca entra no app.** Se você decidir entrar, faz isso na própria página do Kick, numa janela separada.
- **Baixa latência.** Por padrão, você assiste cerca de 3–4 segundos atrás da transmissão, perto do player web do próprio Kick. [Como funciona](#latência-ao-vivo)

## Recursos

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/features-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/features-light.png">
  <img alt="Recursos: navegar, assistir, ler o chat, favoritos locais, temas e seis idiomas funcionam sem conta; enviar mensagens e a lista de canais seguidos do Kick exigem um login opcional." src="docs/images/features-dark.png" width="100%">
</picture>

| Área | O que você tem | Precisa de conta? |
|---|---|---|
| **Navegar** | Lives e categorias, busca de canais, filtro de idioma, ordenação, prévia ao vivo nos cards | Não |
| **Assistir** | Escolha de qualidade, modo cinema, tela cheia, modo Estável / Baixa latência, modo só áudio, informações do canal com seguidores e espectadores | Não |
| **Miniplayer** | Leve a live para uma janela pequena sempre visível (picture-in-picture) que você pode mover e redimensionar; continue navegando ou minimize a janela principal enquanto ela toca | Não |
| **Iluminação cinematográfica** | Um brilho suave ao redor do vídeo que acompanha as cores da live e chega ao painel esquerdo, ao chat e ao menu superior. Vem ativada; desative em Configurações → Aparência ou no menu do player | Não |
| **Canais recomendados** | As sugestões do painel esquerdo seguem a sua região e o seu idioma. A região é lida das configurações do Windows e nunca é enviada a lugar nenhum | Não |
| **Menu superior** | Início, Explorar e Pesquisar no centro; em janelas estreitas os textos viram ícones | Não |
| **Ler o chat** | Insígnias, emotes, regras do chat; ao fechar o chat, a conexão é totalmente encerrada | Não |
| **Favoritos locais** | Salve canais com o botão de estrela; a lista fica só neste computador | Não |
| **Escrever no chat** | Converse com a sua conta Kick | Sim ([opcional](#opções-de-conta-opcional)) |
| **Lista de seguidos do Kick** | Os canais que você segue no Kick e se estão ao vivo; seguir / deixar de seguir com o próprio botão do Kick | Sim ([opcional](#opções-de-conta-opcional)) |
| **Aparência** | Três temas (Preto AMOLED, Escuro, Claro), tamanho da interface de 70% a 130% | Não |
| **Idiomas** | English, Türkçe, Español, Português, Русский, العربية | Não |

O Kick deixa algumas categorias (por exemplo, Slots & Casino) indisponíveis em certas conexões. O RustKicket avisa quando isso acontece e não contorna a restrição.

**Minha visualização conta?** Até onde pudemos verificar, assistir pelo RustKicket ainda não soma ao número de espectadores do canal. O site do Kick informa seus espectadores por uma conexão própria, e não conhecemos nenhum meio oficial para que aplicativos de terceiros façam o mesmo. Imitar o site poderia parecer um bot de visualizações, por isso o RustKicket não faz isso. Adicionaremos esse suporte quando o Kick permitir. Até lá, se você quiser ser contado, assista pelo site do Kick.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/themes-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/themes-light.png">
  <img alt="Temas e idiomas: temas Preto AMOLED, Escuro e Claro, tamanho da interface de 70% a 130%, seis idiomas." src="docs/images/themes-dark.png" width="100%">
</picture>

## Latência ao vivo

No modo **Baixa latência** (o padrão), o RustKicket costuma reproduzir cerca de **3–4 segundos** atrás da transmissão. Um player HLS padrão começa três durações-alvo atrás, o que no Kick dá cerca de 18 segundos.

- **Começa na borda ao vivo.** As playlists do Kick anunciam com antecedência os próximos segmentos de vídeo (`EXT-X-PREFETCH`), e os players padrão ignoram essas linhas. O RustKicket as utiliza: a reprodução começa no segmento que ainda está sendo produzido, e os dados são reproduzidos conforme chegam.
- **Abre rápido.** Em uma conexão rápida, o buffer é preenchido com segmentos já concluídos e o excedente é descartado antes da reprodução, então a transmissão abre mais cedo sem ficar mais atrás. Você pode mudar isso em Configurações → Vídeo.
- **Um buffer que se adapta.** Começa em 3 segundos. Se a conexão travar, ele cresce em etapas até 8 segundos; depois volta a diminuir e retorna à borda ao vivo.
- **Medida, não estimada.** O atraso é calculado pelas marcações de tempo da própria transmissão e exibido ao vivo na barra do player.
- **A qualidade da imagem não é trocada por velocidade.** A qualidade nunca é reduzida automaticamente e é a mesma nos dois modos. O modo **Estável** reproduz mais atrás, para conexões instáveis.

**Comparação com o player web do Kick:** em um teste lado a lado com uma única live (dezembro de 2026), o RustKicket ficou cerca de 1,5 segundo atrás. Boa parte dessa diferença é proposital: o RustKicket mantém prontos cerca de 3 segundos de vídeo, e o player do Kick, cerca de 2, o que deixa mais folga para absorver pequenas oscilações da rede. O resultado varia conforme a live e a sua conexão.

## Capturas de tela

Capturas reais do aplicativo com a interface em inglês. Clique em uma imagem para vê-la em tamanho completo. Lives, nomes e mensagens do chat pertencem aos seus autores.

<p align="center">
  <a href="docs/images/screenshots/watch.webp"><img src="docs/images/screenshots/watch.webp" alt="Live com iluminação cinematográfica" width="100%"></a><br>
  <sub><b>Live com iluminação cinematográfica</b></sub>
</p>

<table>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/home.webp"><img src="docs/images/screenshots/home.webp" alt="Início" width="100%"></a><br><sub><b>Início</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/categories.webp"><img src="docs/images/screenshots/categories.webp" alt="Explorar: categorias" width="100%"></a><br><sub><b>Explorar: categorias</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/category.webp"><img src="docs/images/screenshots/category.webp" alt="Página de categoria" width="100%"></a><br><sub><b>Página de categoria</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/player-menu.webp"><img src="docs/images/screenshots/player-menu.webp" alt="Menu do player: qualidade, modo áudio, iluminação cinematográfica" width="100%"></a><br><sub><b>Menu do player: qualidade, modo áudio, iluminação cinematográfica</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theater.webp"><img src="docs/images/screenshots/theater.webp" alt="Modo cinema" width="100%"></a><br><sub><b>Modo cinema</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-dark.webp"><img src="docs/images/screenshots/theme-dark.webp" alt="Tema escuro" width="100%"></a><br><sub><b>Tema escuro</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-light.webp"><img src="docs/images/screenshots/theme-light.webp" alt="Tema claro" width="100%"></a><br><sub><b>Tema claro</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-general.webp"><img src="docs/images/screenshots/settings-general.webp" alt="Configurações: Geral" width="100%"></a><br><sub><b>Configurações: Geral</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-appearance.webp"><img src="docs/images/screenshots/settings-appearance.webp" alt="Configurações: Aparência" width="100%"></a><br><sub><b>Configurações: Aparência</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-video.webp"><img src="docs/images/screenshots/settings-video.webp" alt="Configurações: Vídeo" width="100%"></a><br><sub><b>Configurações: Vídeo</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-account.webp"><img src="docs/images/screenshots/settings-account.webp" alt="Configurações: Conta" width="100%"></a><br><sub><b>Configurações: Conta</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-about.webp"><img src="docs/images/screenshots/settings-about.webp" alt="Configurações: Sobre" width="100%"></a><br><sub><b>Configurações: Sobre</b></sub></td>
  </tr>
</table>

## Instalação

**Requisitos:** Windows 10 ou 11 (64 bits). Para entrar com uma conta Kick também é preciso o Microsoft Edge
WebView2, que já vem instalado no Windows 11.

1. Baixe `RustKicket-<versão>-setup.exe` na página de [Releases](../../releases).
2. Execute-o. Não é preciso ser administrador; ele instala na sua pasta de usuário e cria atalhos na Área de Trabalho e no
   menu Iniciar.

**Versão portátil:** baixe `RustKicket-<versão>-windows-x64.zip`, extraia em qualquer pasta e execute
`rustkicket.exe`.

Os componentes do GStreamer necessários para o vídeo já vêm nas duas. Para desinstalar, use Configurações do Windows →
Aplicativos; na versão portátil basta apagar a pasta. Se quiser remover também os seus dados pessoais, veja
[Onde os dados ficam guardados?](#onde-os-dados-ficam-guardados)

## Opções de conta (opcional)

O RustKicket tem três níveis de uso. O padrão não precisa de conta; os outros dois são totalmente opcionais e podem
ser ativados ou desativados a qualquer momento.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/account-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/account-light.png">
  <img alt="Opções de conta: convidado (padrão), conta Kick (opcional) e seu próprio app de desenvolvedor (avançado), além de como o login do Kick funciona numa janela separada." src="docs/images/account-dark.png" width="100%">
</picture>

### 1. Sem conta (padrão)

Não há nada para configurar. Navegar, buscar, assistir, ler o chat, os favoritos locais e todas as configurações
funcionam sem conta. Neste nível, nenhum dado de sessão é guardado no seu computador.

### 2. Entrar com a sua conta Kick

**O que acrescenta:** escrever no chat, sua lista de seguidos do Kick, seguir / deixar de seguir no Kick.

**Como funciona:**

- Ao clicar em **Entrar com sua conta Kick**, a página de login real do Kick abre numa janela separada. Você digita a
  sua senha e o código de verificação em duas etapas diretamente no Kick.
- Depois do login, essa janela e o processo de navegador por trás dela são totalmente encerrados.
- O app recebe apenas a chave de sessão que o Kick emite após o login. Ela fica guardada de forma criptografada no
  Gerenciador de Credenciais do Windows.
- Ao clicar em **Sair**, a chave de sessão, os cookies da janela de login e a cópia local da sua lista de seguidos são
  apagados.

### 3. Seu próprio app de desenvolvedor (avançado)

A maioria dos usuários não precisa disso. Se você criou o seu próprio app de desenvolvedor no Kick, pode informar os
dados dele para carregar as listas pela API oficial do Kick e entrar via OAuth oficial.

1. Crie um app de desenvolvedor no Kick e use este URL de redirecionamento:
   `http://localhost:53682/callback`
2. No RustKicket, abra **Configurações → Conta**, expanda a seção **Avançado** e informe o seu **Client ID** e o seu
   **Client Secret**.

| Detalhe | Valor |
|---|---|
| Método de login | OAuth 2.1 (Authorization Code + PKCE) |
| Permissões solicitadas | `user:read`, `chat:write` |
| Client Secret | Guardado no Gerenciador de Credenciais do Windows; nunca gravado no arquivo de configurações nem nos logs |
| Token de acesso | Só na memória; o token de atualização fica no Gerenciador de Credenciais |

Você pode remover esses dados a qualquer momento em **Configurações → Conta**; o app volta a funcionar sem conta.

## Privacidade e segurança

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/privacy-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/privacy-light.png">
  <img alt="Privacidade e segurança: o RustKicket só se conecta aos servidores do Kick, sem análises, anúncios, relatórios de falhas ou rastreadores, e os testes de privacidade verificam isso em cada execução." src="docs/images/privacy-dark.png" width="100%">
</picture>

- **Sem telemetria.** Sem análises, relatórios de falhas, anúncios ou código de rastreamento. Cada execução de
  `cargo test` verifica as dependências e todos os endereços de rede do código-fonte
  ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Só o Kick.** O app só se conecta aos servidores do Kick (incluindo os servidores de vídeo e de imagens). A única exceção são as atualizações: a cada início o app pergunta ao GitHub qual é a versão mais recente e, se houver uma nova, baixa e instala. Nada sobre você é enviado.
- **Sem senhas.** O login acontece na própria página do Kick, num processo separado.
- **Segredos protegidos.** As chaves de sessão e o Client Secret ficam guardados apenas no Gerenciador de Credenciais
  do Windows; nunca são gravados no arquivo de configurações, nos logs ou em mensagens de erro.
- **As proteções de acesso são respeitadas.** Não há nenhuma tentativa de contornar as proteções antibot ou de acesso
  do Kick (Cloudflare, Kasada). As ações protegidas são feitas na própria página do Kick.
- **Sem chaves embutidas.** O código-fonte não contém chaves de API. Os dados do seu app de desenvolvedor ficam no seu
  computador.

Se encontrar um problema de segurança, informe-o em particular ao dono do repositório em vez de abrir uma issue
pública.

### Onde os dados ficam guardados?

| Local | Conteúdo |
|---|---|
| `%APPDATA%\RustKicket` | Configurações e banco de dados local (favoritos, cópia local da lista de seguidos) |
| `%APPDATA%\RustKicket\gunlukler` | Logs (últimos 7 dias) e `cokme.log` (log de falhas) |
| `%LOCALAPPDATA%\RustKicket` | Cache de imagens (até 40 MB) |
| Gerenciador de Credenciais do Windows | Entradas chamadas `RustKicket/…`: chave de sessão, Client Secret (só se for usado) |

> [!TIP]
> Você pode anexar um arquivo de log ao relatar um bug. Dê uma olhada antes de compartilhar: ele contém os nomes dos
> canais que você assistiu.

### Configuração avançada

Alguns endereços internos do site do Kick podem mudar sem aviso. Se isso acontecer, eles podem ser atualizados sem
recompilar o app usando um arquivo `%APPDATA%\RustKicket\uclar.json`. O arquivo é opcional; basta escrever os campos
que mudam, e endereços fora do Kick são ignorados:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Compilar a partir do código-fonte

**Requisitos:** Rust (MSVC), Visual Studio Build Tools (C++) e os arquivos de desenvolvimento do GStreamer.
Este script instala o que estiver faltando:

```powershell
.\tools\setup-dev.ps1
```

| Comando | O que faz |
|---|---|
| `cargo run` | Executa a versão de desenvolvimento |
| `cargo test` | Testes unitários e verificação de privacidade |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Versão sem vídeo (não precisa do GStreamer) |
| `.\tools\build.ps1 -Test -Paket` | Testes + compilação + pacote de distribuição (`dist\*.zip`) |

A documentação para desenvolvedores e os comentários do código-fonte estão em turco.
Mais: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) · Estrutura do código: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) ·
Contribuir: [CONTRIBUTING.md](CONTRIBUTING.md) · Alterações: [CHANGELOG.md](CHANGELOG.md)

### Estrutura do projeto

```
app/          Aplicativo principal (src: código, tests: testes, assets: fontes e ícone)
login-helper/ Assistente da janela de login (programa separado; só roda durante o login)
tools/        Scripts de compilação, empacotamento e medição
docs/         Documentação e resultados de testes
```

## Licença

O código-fonte é licenciado sob [MIT](LICENSE). Os componentes incluídos (GStreamer, FFmpeg, fontes e outros) seguem as
suas próprias licenças: [docs/THIRD-PARTY-LICENSES.md](docs/THIRD-PARTY-LICENSES.md).
