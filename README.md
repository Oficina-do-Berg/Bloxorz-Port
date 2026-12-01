# Bloxorz — Native PC Port (Windows, Linux & macOS)

Port nativo em Rust/OpenGL do clássico **Bloxorz** (2007), criado por **[Oficina-do-Berg](https://github.com/Oficina-do-Berg)**.

> **Aviso Legal:** Este repositório contém **apenas o código-fonte do motor nativo** (licenciado sob **GNU GPL v3.0**). Nenhum gráfico, som ou fase do jogo original está incluído — você fornece o seu próprio arquivo `.swf` original do Bloxorz para gerar o jogo localmente.

---

## Principais Recursos
- **100% fiel ao original:** física, temporização (36 Hz), colisão, pontes, switches e todas as **33 fases**.
- **Gráficos modernos e nítidos:** resolução interna até **4× Ultra HD (`2200×1200`)**, **HD Upscale (CAS)** e **Widescreen Natural** (16:9 / 21:9 sem esticar).
- **FPS desbloqueado + Bloco 3D Suave:** animações fluidas a 60 / 120 / 144 / 240+ FPS com bloco 3D procedural.
- **10 Idiomas ao vivo (`F2`):** English (Original), Português (BR), Español, Français, Deutsch, Italiano, Русский, Polski, Türkçe e Nederlands.
- **Controle plug-and-play:** suporte nativo a PlayStation, Xbox e gamepads genéricos + Mouse e Teclado.
- **Auto-Save inteligente:** salva automaticamente ao passar de fase (`bloxorz_save.json`) com botão **Continuar**.

---

## Como Jogar (3 Passos — Sem Instalar Rust!)

Baixe o `.zip` do seu sistema na aba **[Releases](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases)**, extraia a pasta e siga seu sistema:

### Windows
1. Dê dois cliques em **`Gerar Port (Recomp).cmd`** *(ou arraste seu `.swf` pra cima dele)*.
2. Selecione o seu arquivo `.swf` original do Bloxorz.
3. Pronto! O **`Bloxorz.exe`** portátil será criado na pasta.

### Linux
1. Execute **`./Gerar\ Port\ \(Linux\).sh`** *(ou dê dois cliques se seu gerenciador permitir executar scripts)*.
2. Selecione o seu arquivo `.swf` original do Bloxorz.
3. Pronto! O executável portátil **`./Bloxorz`** será criado na pasta.

### macOS (Apple Silicon M1–M4 e Intel)
1. Dê dois cliques em **`Gerar Port (macOS).command`** *(se o macOS avisar na primeira vez: clique com o botão direito → Abrir)*.
2. Selecione o seu arquivo `.swf` original do Bloxorz no Finder.
3. Pronto! O aplicativo nativo **`Bloxorz.app`** será montado e pode ser arrastado para a pasta *Aplicativos*.

---

## Controles
- **Setas / WASD / Analógico ou D-Pad:** Mover o bloco
- **Espaço / A / X:** Trocar entre os dois blocos divididos
- **F2:** Abrir menu de Configurações
- **F11 / Alt+Enter:** Alternar Tela Cheia
- **ESC / Start:** Pausar

---

## Compilando do Código-Fonte (Desenvolvedores)
Com [Rust](https://rustup.rs) instalado, basta rodar o assistente do seu sistema operacional — ele detecta automaticamente o `cargo`, compila o motor em release e empacota o jogo.

No Linux, instale antes as bibliotecas de desenvolvimento:
```bash
sudo apt install pkg-config libasound2-dev libudev-dev libx11-dev libxi-dev libgl1-mesa-dev
```

## Publicando uma Nova Versão (Windows + Linux + macOS Automáticos)
O workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) compila automaticamente nas máquinas do GitHub os pacotes prontos de **Windows x64**, **Linux x64** e **macOS Universal (Apple Silicon + Intel)**:
- Basta criar uma tag de versão no GitHub (ex.: `v1.0.0`), ou clicar em **Actions → Build & Release → Run workflow**.

---

## Licença
- Código do port: **GNU General Public License v3.0 (`GPL-3.0-or-later`)** — consulte [`LICENSE`](LICENSE).
- Bloxorz original: © Damien Clarke (DX Interactive, 2007).
