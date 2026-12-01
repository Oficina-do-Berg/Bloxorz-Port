# Bloxorz — Port Nativo para PC (Rust)

Motor nativo 1:1 do Bloxorz em Rust. Zero arquivos do jogo original são incluídos no código-fonte: o assistente na raiz (`Gerar Port (Recomp).cmd`) permite escolher onde está o `.swf` original no PC e gera um único executável standalone `Bloxorz.exe` na raiz do projeto com todos os gráficos, áudios e as 33 fases embutidos.

## Uso para o público geral
Na raiz do projeto, basta dar dois cliques em **`Gerar Port (Recomp).cmd`**, selecionar o arquivo `.swf` na janela do Windows e abrir o **`Bloxorz.exe`** gerado na própria raiz.

## Uso via linha de comando (avançado)
```powershell
cargo build --release
.\target\release\bloxorz.exe --recomp "caminho\para\flash_bloxorz.swf" "..\Bloxorz.exe"
```
