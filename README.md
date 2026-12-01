<div align="center">

<img src="bloxorz-pc/assets/icon.png" alt="Bloxorz PC Port Icon" width="104" />

# Bloxorz — Native PC Port

**Reimplementação nativa em Rust & OpenGL do clássico Bloxorz (2007), com gráficos em 4× Ultra HD, Widescreen Natural, FPS desbloqueado, Bloco 3D suave, 10 idiomas e suporte nativo a controles.**

[![Release](https://img.shields.io/github/v/release/Oficina-do-Berg/Bloxorz-Port?color=e86a17&label=Download&style=for-the-badge)](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/Oficina-do-Berg/Bloxorz-Port/release.yml?label=CI%20Build&style=for-the-badge)](https://github.com/Oficina-do-Berg/Bloxorz-Port/actions/workflows/release.yml)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg?style=for-the-badge)](LICENSE)
[![Platforms](https://img.shields.io/badge/Plataformas-Windows%20%7C%20Linux%20%7C%20macOS-2b2b2b?style=for-the-badge)](#como-baixar-e-jogar-3-passos)

[Recursos](#-principais-melhorias) •
[Antes vs. Depois](#-antes-vs-depois) •
[Galeria](#-galeria-de-recursos) •
[Como Jogar](#-como-baixar-e-jogar-3-passos) •
[Controles](#-controles) •
[Compilar](#-compilando-do-código-fonte) •
[Licença](#-licença-e-créditos)

<br />

<img src="docs/screenshots/menu-hero.png" alt="Menu Principal do Bloxorz PC Port em 4x Ultra HD e Widescreen" width="880" />

</div>

---

> **Aviso Legal (Modelo Recomp / Bring Your Own Assets):**  
> Este repositório contém **exclusivamente o código-fonte do motor nativo** sob licença **GNU GPL v3.0**. Nenhum gráfico, áudio ou fase do jogo original em Flash está incluído — o assistente **Gerar Port** usa o arquivo `.swf` original que você já possui para montar o seu jogo nativo localmente em 1 segundo.

---

## ✨ Principais Melhorias

| Recurso | O que muda em relação ao Flash original |
| :--- | :--- |
| **4× Ultra HD & GPU Upscale** | Renderização interna até **2200×1200 (4×)** combinada com filtro **HD Upscale (Hermite + CAS)** em tempo real — bordas, blocos e números nítidos em monitores 1080p, 1440p e 4K. |
| **Widescreen Natural (16:9 e 21:9)** | Preenche toda a tela sem esticar o tabuleiro e sem faixas pretas laterais (com opção de voltar para a proporção clássica quando quiser). |
| **FPS Desbloqueado + Bloco 3D Suave** | Lógica preservada a exatos **36 Hz** (100% fiel à física original), enquanto a rolagem, quedas, pontes e câmera rodam fluidos a **60 / 120 / 144 / 240+ FPS** com bloco 3D procedural. |
| **10 Idiomas ao Vivo (`F2`)** | Troca instantânea sem reiniciar entre **Português (BR)**, **English (Original)**, **Español**, **Français**, **Deutsch**, **Italiano**, **Русский**, **Polski**, **Türkçe** e **Nederlands**. |
| **Controle Plug-and-Play** | Suporte nativo a controles **PlayStation**, **Xbox** e genéricos (com navegação completa em menus, digitação de senhas e detecção automática no painel `F2`), além de Teclado e Mouse. |
| **Auto-Save Inteligente** | Salva automaticamente assim que você completa uma fase (`bloxorz_save.json`), habilitando o botão **Continuar - Fase N** direto no menu principal. |
| **100% Portátil & Multiplataforma** | Gera um jogo nativo autônomo (`Bloxorz.exe` no Windows, `./Bloxorz` no Linux ou `Bloxorz.app` no macOS) — sem Flash Player, sem navegador e sem dependências externas. |

---

## 🔍 Antes vs. Depois

Compare o modo **1× Clássico (Flash original 550×300)** com o modo **4× Ultra HD + HD Upscale + Widescreen Natural + Bloco 3D** rodando exatamente na mesma fase:

<table>
  <tr>
    <th align="center">Original 1× (Clássico 2007)</th>
    <th align="center">Port 4× Ultra HD + Widescreen Natural</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/compare-classic-1x.png" alt="Bloxorz 1x Clássico" /></td>
    <td><img src="docs/screenshots/compare-hd-4x-widescreen.png" alt="Bloxorz 4x Ultra HD Widescreen" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Resolução 550×300 • Faixas pretas • Texturas suaves • Bloco 2D</sub></td>
    <td align="center"><sub>Resolução 4× (2200×1200) • Sem faixas • GPU CAS HD • Bloco 3D • HUD PT-BR</sub></td>
  </tr>
</table>

---

## 🖼️ Galeria de Recursos

### Menu de Configurações Moderno (`F2`)
Interface leve, responsiva e intuitiva — altere idioma, resolução, nitidez, widescreen, limite de FPS, bloco 3D e tela cheia em tempo real, com **indicador de controle conectado** e navegação completa por teclado, mouse ou gamepad:

<div align="center">
  <img src="docs/screenshots/settings-f2.png" alt="Menu de Configurações F2 do Bloxorz PC Port" width="840" />
</div>

<br />

### Suporte Real a Monitores 21:9 Ultrawide
O fundo atmosférico se estende de forma contínua para as laterais sem emendas e sem distorcer a geometria isométrica das fases:

<div align="center">
  <img src="docs/screenshots/ultrawide-21x9.png" alt="Bloxorz rodando em 21:9 Ultrawide sem esticar" width="880" />
</div>

<br />

### Tela de Abertura Nativa em 4× HD
Substitui o antigo retângulo branco do Flash por uma apresentação animada em alta definição com créditos respeitosos ao criador original:

<div align="center">
  <img src="docs/screenshots/intro-splash.png" alt="Tela de abertura Portado por Oficina-do-Berg" width="760" />
</div>

---

## 🚀 Como Baixar e Jogar (3 Passos)

> **Não precisa instalar Rust nem saber programação!** Os pacotes prontos já incluem o motor nativo compilado.

1. Acesse a página **[Releases (Downloads)](https://github.com/Oficina-do-Berg/Bloxorz-Port/releases/latest)** e baixe o `.zip` do seu sistema:
   - **Windows (x64):** `Bloxorz-PC-Port-Windows-x64.zip`
   - **Linux (x64):** `Bloxorz-PC-Port-Linux-x64.zip`
   - **macOS (Apple Silicon M1–M4 e Intel):** `Bloxorz-PC-Port-macOS-Universal.zip`
2. Extraia a pasta baixada e abra o assistente do seu sistema:
   - **Windows:** dê dois cliques em **`Gerar Port (Recomp).cmd`** *(ou arraste seu `.swf` direto pra cima dele)*
   - **Linux:** execute **`./Gerar\ Port\ \(Linux\).sh`**
   - **macOS:** dê dois cliques em **`Gerar Port (macOS).command`** *(na primeira vez, se o macOS avisar, clique com o botão direito → **Abrir**)*
3. Na janela que abrir, selecione o seu arquivo original **`bloxorz.swf`**.

Em **1 segundo**, o jogo nativo será montado na própria pasta:
- **Windows:** `Bloxorz.exe` *(arquivo único portátil — pode copiar para onde quiser!)*
- **Linux:** `./Bloxorz` *(executável único portátil)*
- **macOS:** `Bloxorz.app` *(aplicativo nativo pronto para arrastar para a pasta **Aplicativos**)*

---

## 🎮 Controles

| Ação | Teclado | Controle (PS / Xbox) | Mouse |
| :--- | :---: | :---: | :---: |
| **Mover o bloco** | `Setas` ou `W A S D` | `D-Pad` ou `Analógico Esq.` | — |
| **Trocar blocos divididos** | `Espaço` | `✕ / A` ou `L1 / R1` | — |
| **Confirmar / Selecionar** | `Enter` / `Espaço` | `✕ / A` | Clique esquerdo |
| **Pausar / Voltar** | `ESC` | `Options / Start` ou `○ / B` | Botão *Menu* |
| **Configurações do Port** | `F2` | `Share / Select / Back` | Botão *Configurações (F2)* |
| **Alternar Tela Cheia** | `F11` ou `Alt + Enter` | Menu `F2` | Menu `F2` |

---

## 💾 Auto-Save e Configurações

O jogo cria dois arquivos simples em JSON para guardar seu progresso e preferências:
- **`bloxorz_save.json`** — salvo imediatamente ao concluir cada fase (guarda fase atual, melhor fase, tempo, movimentos e quedas).
- **`bloxorz_config.json`** — guarda idioma, resolução, FPS, widescreen e opções visuais.

> No **Windows** e **Linux**, ambos ficam na mesma pasta do executável (100% portátil). No **macOS (`Bloxorz.app`)**, ficam em `~/Library/Application Support/Bloxorz-Oficina-do-Berg/`.

---

## 🛠️ Compilando do Código-Fonte

<details>
<summary>Clique para expandir instruções para desenvolvedores (Rust / Cargo)</summary>

1. Instale o [Rust](https://rustup.rs).
2. No **Linux**, instale as dependências de janela, áudio e controle:
   ```bash
   sudo apt install pkg-config libasound2-dev libudev-dev libx11-dev libxi-dev libgl1-mesa-dev
   ```
3. Clone o repositório e execute o assistente do seu sistema operacional — ele compila o motor em modo `release` automaticamente e empacota o jogo:
   ```bash
   git clone https://github.com/Oficina-do-Berg/Bloxorz-Port.git
   cd Bloxorz-Port
   ```
4. Ou compile manualmente via CLI:
   ```bash
   cd bloxorz-pc
   cargo build --release
   # Windows / Linux (executável único embutido):
   ./target/release/bloxorz --recomp "/caminho/para/bloxorz.swf" "../Bloxorz"
   # macOS (pacote externo para Bloxorz.app/Contents/Resources):
   ./target/release/bloxorz --recomp-pack "/caminho/para/bloxorz.swf" "bloxorz.obrg"
   ```

</details>

---

## 📄 Licença e Créditos

- **Port Nativo & Motor Rust:** Copyright © 2026 **[Oficina-do-Berg](https://github.com/Oficina-do-Berg)** — licenciado sob **GNU General Public License v3.0 (`GPL-3.0-or-later`)**. Consulte o arquivo [`LICENSE`](LICENSE) para os termos completos.
- **Jogo Original:** *Bloxorz* foi criado originalmente por **Damien Clarke** (*DX Interactive*, 2007). Todos os direitos sobre os assets originais do arquivo `.swf` pertencem aos seus respectivos autores.

---

<div align="center">
  Feito com carinho por <a href="https://github.com/Oficina-do-Berg"><strong>Oficina-do-Berg</strong></a> • Se curtiu o port, deixe uma ⭐ no repositório!
</div>
