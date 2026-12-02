<div align="center">

<h1><img src="bloxorz-pc/assets/icon.png" width="44" height="44" align="absmiddle" alt="Bloxorz" />&nbsp; Bloxorz — Native PC Port</h1>

**Unofficial Native Desktop Port & Remaster Enhancement Layer (Windows • Linux • macOS)**  
*Built from scratch in Rust + OpenGL (Macroquad • Rodio • Gilrs) — Zero Flash Player Required*

[![Windows](https://img.shields.io/badge/Windows-10%2F11%20(x64)-0078D6?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-x64%20(Steam%20Deck)-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon%20%26%20Intel-000000?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)
[![Engine](https://img.shields.io/badge/Engine-Rust%20%2B%20OpenGL-DEA584?style=for-the-badge&logo=rust&logoColor=black)](#how-the-build-pipeline-works--arquitetura-técnica)
[![Graphics](https://img.shields.io/badge/Graphics-4x%20Ultra%20HD%20%2B%20Widescreen-E86A17?style=for-the-badge)](#screenshots--capturas-de-tela--capturas-de-pantalla)
[![FPS](https://img.shields.io/badge/Frame%20Rate-Unlocked%20%2F%20240%2B%20FPS-16A34A?style=for-the-badge)](#english)
[![License](https://img.shields.io/badge/License-GPLv3-2563EB?style=for-the-badge)](LICENSE)
[![By](https://img.shields.io/badge/GitHub-Oficina--do--Berg-181717?style=for-the-badge&logo=github)](https://github.com/Oficina-do-Berg)

<p>
  <a href="https://recomplauncher.com/game/bloxorz-port"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="48"></picture></a>
</p>

### Select Your Language / Escolha seu Idioma / Elige tu Idioma

[**English**](#english) &nbsp;•&nbsp; [**Português (Brasil)**](#português-brasil) &nbsp;•&nbsp; [**Español**](#español)

</div>

---

## Screenshots / Capturas de Tela / Capturas de Pantalla

<div align="center">
  <img src="docs/screenshots/menu-hero.png" alt="Bloxorz Native PC Port — 4x Ultra HD Main Menu & Widescreen" width="96%"/>
  <p><em>4× Ultra HD Main Menu with Procedural 3D Block, Natural Widescreen, Auto-Save Continue &amp; Live Localization</em></p>
</div>

<div align="center">
  <img src="docs/screenshots/settings-f2-en.png" alt="Live In-Game F2 Settings Modal (English)" width="48%"/>
  <img src="docs/screenshots/settings-f2.png" alt="Menu de Configurações F2 ao Vivo (Português BR)" width="48%"/>
  <p><em>Live In-Game <code>F2</code> Settings Dashboard (10 Languages, Instant Graphics Toggles &amp; Plug-and-Play Controller Detection)</em></p>
</div>

<div align="center">
  <img src="docs/screenshots/ultrawide-21x9.png" alt="Bloxorz Native PC Port — True 21:9 Ultrawide Gameplay" width="96%"/>
  <p><em>Seamless Natural Widescreen up to 21:9 Ultrawide (Zero Stretching, Zero Black Bars, Crisp 4× HD Board &amp; HUD)</em></p>
</div>

<div align="center">
  <img src="docs/screenshots/compare-classic-1x.png" alt="Classic 1x 2007 Flash Original (550x300)" width="48%"/>
  <img src="docs/screenshots/compare-hd-4x-widescreen.png" alt="4x Ultra HD + GPU CAS Upscaler + Natural Widescreen + 3D Block" width="48%"/>
  <p><em>Left: Classic <code>1×</code> Original (550×300 Letterboxed, 2D Sprite) • Right: <code>4× Ultra HD</code> + GPU CAS Sharpening + Natural Widescreen + Smooth 3D Block</em></p>
</div>

---

# English

## About the Project
This repository hosts an unofficial **Native Desktop Port & Remaster Enhancement Layer (Windows, Linux & macOS)** for the classic 2007 puzzle game **Bloxorz**, crafted by [Oficina do Berg](https://github.com/Oficina-do-Berg).

Instead of running inside a discontinued Flash plugin or browser emulator, this port provides a clean-room **Rust + OpenGL** engine that faithfully reproduces the exact **36 Hz** game physics, switches, bridges, splits, and all **33 original stages** natively on **Windows (`x64`), Linux (`x64` / Steam Deck), and macOS (Universal Apple Silicon `M1–M4` & Intel)** with modern PC quality-of-life upgrades.

> [!IMPORTANT]
> **Clean-Room BYO-SWF (*Bring Your Own SWF*) Architecture:**  
> This repository contains **zero copyrighted game assets, sprites, audio, or original SWF data**. To build and play, you supply your own legally obtained **`bloxorz.swf`** file; the included **Recomp Wizard** extracts the 518 images, 29 sounds, and 33 stages locally on your machine in ~1 second and produces a self-contained native executable (`Bloxorz.exe`, `./Bloxorz`, or `Bloxorz.app`).

---

## Exclusive PC Features & Enhancements

* **4× Ultra HD Internal Resolution & Real-Time GPU Sharpening (`F2`):**
  * Switch live between **`1×` Classic (`550×300`)**, **`2×` HD (`1100×600`)**, and **`4×` Ultra HD (`2200×1200`)**.
  * Custom GPU **Hermite + Contrast Adaptive Sharpening (CAS)** shader restores crisp edges across tiles, switches, and bitmap digits without losing the authentic 2007 aesthetic.
* **Natural Widescreen (16:9 & 21:9 Ultrawide):**
  * Seamlessly extends the atmospheric sky across the entire monitor with **zero aspect-ratio stretching** and **zero black pillarboxes** (toggleable back to Classic aspect ratio anytime).
* **Unlocked High-FPS & Smooth 3D Block:**
  * Exact original **36 Hz** tick logic paired with full sub-frame animation interpolation (**60 / 120 / 144 / 240+ FPS / Unlimited**), smooth rolling/tumbling **procedural 3D metallic block**, and smooth tile-build & shatter motion.
* **10 Languages Live — Zero Restart (`F2`):**
  * Switch on the fly between **English (Original)**, **Português (BR)**, **Español**, **Français**, **Deutsch**, **Italiano**, **Русский**, **Polski**, **Türkçe**, and **Nederlands** with 3× supersampled glowing HUD typography.
* **Native Gamepad, Mouse & Keyboard Support:**
  * Plug-and-play **PlayStation, Xbox, and generic controllers** (`gilrs`) with full menu navigation, passcode digit picker, live controller status pill in `F2`, and smart auto-hiding mouse cursor.
* **Smart Auto-Save & Portable Single-Binary Build:**
  * Automatically saves your progress (`bloxorz_save.json`) the moment you clear a stage and adds a **`Continue - Stage N`** button directly to the Main Menu.
* **16 Achievements, Leaderboards & Rich Presence (`RecompAchievements v1`):**
  * Built-in support for the official **RecompAchievements (`RL_SESSION`)** protocol (`docs/recomp-achievements.json`) with **16 unlockable achievements**, **2 full-run leaderboards** (Fewest Moves & Fastest Run), live Rich Presence, plus sleek native 4× HD in-game achievement toasts when playing standalone.

---

## Quick Start (Windows • Linux • macOS)

### Option 1 — Prebuilt Releases (Recommended — No Rust Required!)
1. Download the `.zip` for your OS from **[Releases](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)**:
   * **Windows (`x64`):** `Bloxorz-PC-Port-Windows-x64.zip`
   * **Linux (`x64`):** `Bloxorz-PC-Port-Linux-x64.zip`
   * **macOS (Apple Silicon & Intel Universal):** `Bloxorz-PC-Port-macOS-Universal.zip`
2. Extract the archive and run the setup wizard for your platform:
   * **Windows:** Double-click **`Gerar Port (Recomp).cmd`** *(or drag your `.swf` directly onto it)*.
   * **Linux / Steam Deck:** Run **`./Gerar\ Port\ \(Linux\).sh`** in Terminal.
   * **macOS:** Double-click **`Gerar Port (macOS).command`** *(first launch from a downloaded ZIP: right-click → **Open**)*.
3. Pick your original **`bloxorz.swf`** file in the native file picker. In ~1 second your standalone game (`Bloxorz.exe`, `./Bloxorz`, or `Bloxorz.app`) is ready to play — move or copy it anywhere!

### Option 2 — Build from Source
<details>
<summary>Expand developer build instructions (Rust / Cargo)</summary>

1. Install [Rust](https://rustup.rs).
2. On **Linux**, install window/audio/gamepad dev libraries:
   ```bash
   sudo apt install pkg-config libasound2-dev libudev-dev libx11-dev libxi-dev libgl1-mesa-dev
   ```
3. Clone and run your OS wizard (auto-builds `release` and packs your SWF):
   ```bash
   git clone https://github.com/Oficina-do-Berg/Bloxorz-Port.git
   cd Bloxorz-Port
   ```

</details>

### Controls
| Action | Keyboard | Controller (PS / Xbox) | Mouse |
| :--- | :---: | :---: | :---: |
| **Roll Block** | `Arrow Keys` / `W A S D` | `D-Pad` / `Left Stick` | — |
| **Switch Split Blocks** | `Space` | `✕ / A` or `L1 / R1` | — |
| **Confirm / Select** | `Enter` / `Space` | `✕ / A` | Left Click |
| **Pause / Back** | `ESC` | `Options / Start` or `○ / B` | *Menu* button |
| **PC Settings (`F2`)** | `F2` | `Share / Select / Back` | *Settings (F2)* |
| **Toggle Fullscreen** | `F11` / `Alt + Enter` | `F2` Menu | `F2` Menu |

---

# Português (Brasil)

## Sobre o Projeto
Este repositório hospeda um **Port Nativo para PC & Camada de Remasterização (Windows, Linux e macOS)** não oficial do clássico jogo de quebra-cabeça **Bloxorz** (2007), desenvolvido por [Oficina do Berg](https://github.com/Oficina-do-Berg).

Em vez de depender de um Flash Player descontinuado ou emulador de navegador, o port traz um motor escrito do zero em **Rust + OpenGL** que executa a física exata de **36 Hz**, switches, pontes, divisões e todas as **33 fases originais** nativamente no **Windows (`x64`), Linux (`x64` / Steam Deck) e macOS (Universal Apple Silicon `M1–M4` e Intel)** com melhorias modernas de qualidade de vida.

> [!IMPORTANT]
> **Arquitetura Clean-Room BYO-SWF (*Bring Your Own SWF*):**  
> Este repositório contém **zero arquivos com direitos autorais, sprites, áudios ou dados do SWF original**. Para montar e jogar, você fornece o seu próprio arquivo **`bloxorz.swf`**; o assistente integrado extrai localmente as 518 imagens, 29 sons e 33 fases em ~1 segundo e gera um jogo nativo autônomo (`Bloxorz.exe`, `./Bloxorz` ou `Bloxorz.app`).

---

## Melhorias e Recursos Exclusivos no PC

* **Resolução Interna 4× Ultra HD & GPU Upscale (`F2`):**
  * Alterne em tempo real entre **`1×` Original (`550×300`)**, **`2×` HD (`1100×600`)** e **`4×` Ultra HD (`2200×1200`)**.
  * Shader GPU **Hermite + CAS (Contrast Adaptive Sharpening)** que entrega bordas, blocos e dígitos nítidos em monitores Full HD, QHD e 4K mantendo a estética original de 2007.
* **Widescreen Natural (16:9 e 21:9 Ultrawide):**
  * Estende o fundo atmosférico por toda a tela **sem esticar o tabuleiro** e **sem faixas pretas** (com opção de voltar à proporção clássica a qualquer momento).
* **FPS Desbloqueado + Bloco 3D Suave:**
  * Lógica fiel a exatos **36 Hz** combinada com interpolação completa de animações (**60 / 120 / 144 / 240+ FPS / Ilimitado**), **bloco 3D metálico procedural** com rolagem/queda suaves e transição fluida das peças.
* **10 Idiomas ao Vivo (`F2`):**
  * Troca instantânea sem reiniciar entre **Português (BR)**, **English (Original)**, **Español**, **Français**, **Deutsch**, **Italiano**, **Русский**, **Polski**, **Türkçe** e **Nederlands** com tipografia renderizada em alta definição.
* **Controle Plug-and-Play, Mouse e Teclado:**
  * Suporte nativo a controles **PlayStation, Xbox e genéricos** com navegação nos menus, seletor de senhas, indicador de controle no menu `F2` e ocultação inteligente do cursor.
* **Auto-Save Inteligente & Executável Portátil:**
  * Salva automaticamente o progresso (`bloxorz_save.json`) assim que você passa de fase, liberando o botão **`Continuar - Fase N`** direto no menu principal.
* **16 Conquistas, Leaderboards & Rich Presence (`RecompAchievements v1`):**
  * Suporte nativo ao protocolo oficial **RecompAchievements (`RL_SESSION`)** ([`docs/recomp-achievements.json`](docs/recomp-achievements.json)) com **16 conquistas**, **2 rankings** (Menor nº de movimentos e Menor tempo), Rich Presence ao vivo e banner nativo em 4× HD quando jogado fora do launcher.

---

## Instalação Passo a Passo (Windows • Linux • macOS)

### Opção 1 — Pacotes Prontos nos Releases (Recomendado — Sem Instalar Rust!)
1. Baixe o `.zip` do seu sistema na página **[Releases](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)**:
   * **Windows (`x64`):** `Bloxorz-PC-Port-Windows-x64.zip`
   * **Linux (`x64`):** `Bloxorz-PC-Port-Linux-x64.zip`
   * **macOS (Apple Silicon e Intel Universal):** `Bloxorz-PC-Port-macOS-Universal.zip`
2. Extraia a pasta e abra o assistente do seu sistema:
   * **Windows:** Dê dois cliques em **`Gerar Port (Recomp).cmd`** *(ou arraste seu `.swf` direto pra cima dele)*.
   * **Linux / Steam Deck:** Execute **`./Gerar\ Port\ \(Linux\).sh`** no terminal.
   * **macOS:** Dê dois cliques em **`Gerar Port (macOS).command`** *(na 1ª vez, se o macOS avisar: clique com o botão direito → **Abrir**)*.
3. Selecione o seu arquivo original **`bloxorz.swf`** na janela que abrir. Em ~1 segundo o jogo pronto (`Bloxorz.exe`, `./Bloxorz` ou `Bloxorz.app`) será criado — você pode copiá-lo ou movê-lo para onde quiser!

### Controles
| Ação | Teclado | Controle (PS / Xbox) | Mouse |
| :--- | :---: | :---: | :---: |
| **Mover o bloco** | `Setas` / `W A S D` | `D-Pad` / `Analógico Esq.` | — |
| **Trocar blocos divididos** | `Espaço` | `✕ / A` ou `L1 / R1` | — |
| **Confirmar / Selecionar** | `Enter` / `Espaço` | `✕ / A` | Clique esquerdo |
| **Pausar / Voltar** | `ESC` | `Options / Start` ou `○ / B` | Botão *Menu* |
| **Configurações (`F2`)** | `F2` | `Share / Select / Back` | *Configurações (F2)* |
| **Tela Cheia** | `F11` / `Alt + Enter` | Menu `F2` | Menu `F2` |

---

# Español

## Acerca del Proyecto
Este repositorio aloja un **Port Nativo para PC y Capa de Remasterización (Windows, Linux y macOS)** no oficial del clásico juego de puzles **Bloxorz** (2007), desarrollado por [Oficina do Berg](https://github.com/Oficina-do-Berg).

En lugar de depender del desaparecido Flash Player o un emulador web, este port ofrece un motor escrito desde cero en **Rust + OpenGL** que ejecuta la física exacta de **36 Hz**, interruptores, puentes, divisiones y los **33 niveles originales** de forma nativa en **Windows (`x64`), Linux (`x64` / Steam Deck) y macOS (Universal Apple Silicon `M1–M4` e Intel)**.

> [!IMPORTANT]
> **Arquitectura Clean-Room BYO-SWF (*Bring Your Own SWF*):**  
> Este repositorio **no contiene gráficos, sonidos ni archivos con derechos de autor del SWF original**. Para crear tu copia jugable, solo seleccionas tu propio archivo **`bloxorz.swf`**; el asistente extrae localmente los recursos en ~1 segundo y genera un ejecutable nativo independiente (`Bloxorz.exe`, `./Bloxorz` o `Bloxorz.app`).

---

## Mejoras Exclusivas para PC

* **Resolución Interna 4× Ultra HD y GPU Upscale (`F2`):** cambia en vivo entre `1×` (`550×300`), `2×` (`1100×600`) y `4×` Ultra HD (`2200×1200`) con filtro GPU **Hermite + CAS**.
* **Widescreen Natural (16:9 y 21:9 Ultrawide):** extiende el fondo atmosférico por toda la pantalla sin estirar el tablero y sin barras negras.
* **FPS Desbloqueado y Bloque 3D Suave:** lógica fiel a **36 Hz** con interpolación fluida (**60 / 120 / 144 / 240+ FPS**) y bloque 3D metálico procedural.
* **10 Idiomas en Vivo (`F2`):** cambia al instante sin reiniciar entre **Español**, **English**, **Português (BR)**, **Français**, **Deutsch**, **Italiano**, **Русский**, **Polski**, **Türkçe** y **Nederlands**.
* **Mando Plug-and-Play y Auto-Guardado Inteligente:** compatibilidad nativa con mandos **PlayStation / Xbox / genéricos** y guardado automático inmediato al superar cada fase (`bloxorz_save.json`).
* **16 Logros, Clasificaciones y Rich Presence (`RecompAchievements v1`):** soporte nativo del protocolo **RecompAchievements (`RL_SESSION`)** con 16 logros desbloqueables, 2 tablas de clasificación y notificaciones 4× HD dentro del juego.

---

## Instalación en 3 Pasos (Sin Instalar Rust)
1. Descarga el `.zip` para tu sistema desde **[Releases](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)** (`Windows-x64`, `Linux-x64` o `macOS-Universal`).
2. Descomprime la carpeta y abre el asistente de tu sistema:
   * **Windows:** doble clic en **`Gerar Port (Recomp).cmd`**.
   * **Linux / Steam Deck:** ejecuta **`./Gerar\ Port\ \(Linux\).sh`**.
   * **macOS:** doble clic en **`Gerar Port (macOS).command`** *(clic derecho → **Abrir** la primera vez)*.
3. Elige tu archivo original **`bloxorz.swf`** y en ~1 segundo tendrás tu juego nativo listo para jugar (`Bloxorz.exe`, `./Bloxorz` o `Bloxorz.app`).

---

## How the Build Pipeline Works / Arquitetura Técnica

```mermaid
flowchart LR
    SWF["User's bloxorz.swf<br/>(Local only • Git-ignored)"] -->|--recomp / --recomp-pack| EXT["Rust SWF Extractor<br/>518 Bitmaps • 29 Sounds • 33 Stages"]
    EXT -->|OBRGPAK1 Bundle| PACK["Self-Contained Pack<br/>(Appended ELF/PE or bloxorz.obrg)"]
    SRC["bloxorz-pc/src/<br/>36 Hz Core • 3D Block • GPU CAS<br/>Widescreen • 10 Langs • Gamepad"] -->|Cargo Release| ENG["Native Rust + OpenGL Engine<br/>Windows • Linux • macOS Universal"]
    ENG --> DIST["Standalone Native App<br/>Bloxorz.exe • ./Bloxorz • Bloxorz.app"]
    PACK --> DIST
```

---

## Legal Notice / Aviso Legal

* **EN:** Non-commercial, fan-made preservation and interoperability port licensed under **GNU GPL v3.0** ([`LICENSE`](LICENSE)), not affiliated with or endorsed by Damien Clarke or DX Interactive. *Bloxorz* and all original game assets remain property of their respective owners. Zero proprietary SWF data or original assets are hosted or distributed in this repository.
* **PT:** Projeto de preservação e portabilidade feito por fãs, sem fins lucrativos e licenciado sob **GNU GPL v3.0** ([`LICENSE`](LICENSE)), sem afiliação com Damien Clarke ou DX Interactive. *Bloxorz* e seus assets originais pertencem aos seus respectivos autores. Nenhum dado proprietário ou recurso do `.swf` original está incluído neste repositório.
* **ES:** Proyecto no comercial hecho por fans con fines de preservación e interoperabilidad bajo licencia **GNU GPL v3.0** ([`LICENSE`](LICENSE)), sin afiliación con Damien Clarke ni DX Interactive. *Bloxorz* y sus recursos originales pertenecen a sus respectivos propietarios. Este repositorio no aloja ni distribuye ningún archivo del `.swf` original.

<div align="center">
  <br/>
  Developed by <a href="https://github.com/Oficina-do-Berg"><strong>Oficina do Berg</strong></a>
</div>
