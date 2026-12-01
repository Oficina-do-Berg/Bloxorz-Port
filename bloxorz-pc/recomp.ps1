param(
    [string]$InputSwf = ""
)

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Application]::EnableVisualStyles()

$ProjectDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RootDir    = Split-Path -Parent $ProjectDir
$EngineExe  = Join-Path $ProjectDir "target\release\bloxorz.exe"
$OutputExe  = Join-Path $RootDir "Bloxorz.exe"

Clear-Host
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "          BLOXORZ PC PORT - GERADOR DE EXECUTAVEL           " -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Este assistente transforma o arquivo original do Bloxorz (.swf)"
Write-Host "em um jogo nativo de PC (Bloxorz.exe) pronto para jogar!"
Write-Host ""

# -------------------------------------------------------------------------
# Passo 1: Escolher onde esta o arquivo .swf do jogo
# -------------------------------------------------------------------------
$SwfPath = ""

if ($InputSwf -and (Test-Path -LiteralPath $InputSwf)) {
    $SwfPath = (Resolve-Path -LiteralPath $InputSwf).Path
    Write-Host "[1/3] Arquivo recebido:" -ForegroundColor Yellow
    Write-Host "      $SwfPath"
} else {
    Write-Host "[1/3] Na janela que abriu, escolha onde esta o arquivo .swf do Bloxorz..." -ForegroundColor Yellow

    $Dialog = New-Object System.Windows.Forms.OpenFileDialog
    $Dialog.Title = "Selecione o arquivo original do jogo Bloxorz (.swf)"
    $Dialog.Filter = "Arquivo Flash do Bloxorz (*.swf)|*.swf|Todos os arquivos (*.*)|*.*"
    $Dialog.InitialDirectory = $RootDir

    # Janela invisivel no topo para garantir que o seletor de arquivos nao fique escondido atras do CMD
    $TopForm = New-Object System.Windows.Forms.Form
    $TopForm.TopMost = $true
    $TopForm.StartPosition = "CenterScreen"

    $Result = $Dialog.ShowDialog($TopForm)
    $TopForm.Dispose()

    if ($Result -ne [System.Windows.Forms.DialogResult]::OK -or [string]::IsNullOrWhiteSpace($Dialog.FileName)) {
        Write-Host ""
        Write-Host "Operacao cancelada: nenhum arquivo foi selecionado." -ForegroundColor DarkYellow
        Write-Host ""
        Read-Host "Pressione ENTER para fechar"
        exit 0
    }

    $SwfPath = $Dialog.FileName
    Write-Host "      Selecionado: $SwfPath" -ForegroundColor Gray
}

# -------------------------------------------------------------------------
# Passo 2: Garantir que o motor nativo esteja compilado
# -------------------------------------------------------------------------
Write-Host ""
Write-Host "[2/3] Preparando motor nativo do jogo..." -ForegroundColor Yellow

$CargoCmd = Get-Command "cargo" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -First 1
if (-not $CargoCmd -and (Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe")) {
    $CargoCmd = "$env:USERPROFILE\.cargo\bin\cargo.exe"
}

$SrcDir    = Join-Path $ProjectDir "src"
$CargoToml = Join-Path $ProjectDir "Cargo.toml"
$NeedsBuild = -not (Test-Path -LiteralPath $EngineExe)
if (-not $NeedsBuild -and $CargoCmd -and (Test-Path -LiteralPath $SrcDir) -and (Test-Path -LiteralPath $CargoToml)) {
    # Se o codigo-fonte local existir e foi alterado depois do ultimo build, recompila automaticamente
    $ExeTime = (Get-Item -LiteralPath $EngineExe).LastWriteTimeUtc
    $NewerSrc = Get-ChildItem -Path $SrcDir -Filter "*.rs" -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTimeUtc -gt $ExeTime }
    if ($NewerSrc) {
        $NeedsBuild = $true
    }
}

if ($NeedsBuild) {
    if (-not $CargoCmd) {
        Write-Host ""
        Write-Host "ERRO: O compilador Rust nao foi encontrado neste computador e o motor ainda nao foi compilado." -ForegroundColor Red
        Write-Host "Instale o Rust em https://rustup.rs e tente novamente." -ForegroundColor Yellow
        Write-Host ""
        Read-Host "Pressione ENTER para fechar"
        exit 1
    }

    Write-Host "      Compilando pela primeira vez (isso pode levar ~30 segundos)..." -ForegroundColor Gray
    Push-Location $ProjectDir
    try {
        & $CargoCmd build --release --quiet
        if ($LASTEXITCODE -ne 0) {
            throw "Falha ao compilar o motor em Rust."
        }
    } catch {
        Write-Host ""
        Write-Host "ERRO ao compilar o motor: $_" -ForegroundColor Red
        Read-Host "Pressione ENTER para fechar"
        exit 1
    } finally {
        Pop-Location
    }
}

# -------------------------------------------------------------------------
# Passo 3: Extrair o SWF e gerar o Bloxorz.exe unico na raiz do projeto!
# -------------------------------------------------------------------------
Write-Host ""
Write-Host "[3/3] Extraindo graficos, sons e as 33 fases e criando Bloxorz.exe..." -ForegroundColor Yellow

$StatusFile = [System.IO.Path]::GetTempFileName()
try {
    $Psi = New-Object System.Diagnostics.ProcessStartInfo
    $Psi.FileName = $EngineExe
    $Psi.Arguments = "--recomp `"$SwfPath`" `"$OutputExe`" `"$StatusFile`""
    $Psi.UseShellExecute = $false
    $Psi.CreateNoWindow = $true

    $Proc = [System.Diagnostics.Process]::Start($Psi)
    $Proc.WaitForExit()

    $StatusText = ""
    if (Test-Path -LiteralPath $StatusFile) {
        $StatusText = (Get-Content -LiteralPath $StatusFile -Raw -Encoding UTF8)
        if ($null -ne $StatusText) { $StatusText = $StatusText.Trim() } else { $StatusText = "" }
    }

    if ($Proc.ExitCode -ne 0 -or $StatusText.StartsWith("ERRO|")) {
        $CleanErr = $StatusText -replace "^ERRO\|", ""
        if ([string]::IsNullOrWhiteSpace($CleanErr)) {
            $CleanErr = "Nao foi possivel gerar o executavel a partir do arquivo selecionado."
        }
        Write-Host ""
        Write-Host "NAO FOI POSSIVEL GERAR O JOGO:" -ForegroundColor Red
        Write-Host "  $CleanErr" -ForegroundColor Red
        [System.Windows.Forms.MessageBox]::Show(
            $CleanErr,
            "Bloxorz PC Port - Erro no Arquivo",
            [System.Windows.Forms.MessageBoxButtons]::OK,
            [System.Windows.Forms.MessageBoxIcon]::Warning
        ) | Out-Null
        Write-Host ""
        Read-Host "Pressione ENTER para fechar"
        exit 1
    }
} finally {
    Remove-Item -LiteralPath $StatusFile -Force -ErrorAction SilentlyContinue
}

Write-Host ""
Write-Host "============================================================" -ForegroundColor Green
Write-Host "  PRONTO! Seu jogo de PC foi criado na pasta principal:     " -ForegroundColor Green
Write-Host "  -> Bloxorz.exe                                            " -ForegroundColor White
Write-Host "============================================================" -ForegroundColor Green
Write-Host ""
Write-Host "  Dica: Todos os graficos, sons e fases ja estao embutidos" -ForegroundColor Gray
Write-Host "  dentro do 'Bloxorz.exe'. Voce pode ate copia-lo para a" -ForegroundColor Gray
Write-Host "  Area de Trabalho se quiser!" -ForegroundColor Gray
Write-Host ""

$OpenNow = Read-Host "Deseja abrir o Bloxorz agora? [S/N] (aperte ENTER para Sim)"
if ([string]::IsNullOrWhiteSpace($OpenNow) -or $OpenNow.Trim().ToUpper().StartsWith("S")) {
    Start-Process -FilePath $OutputExe -WorkingDirectory $RootDir
}
