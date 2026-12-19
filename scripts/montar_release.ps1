# Monta os dois zips de uma versão do AURIX RX para subir numa release do GitHub:
#   AURIX-RX-vX.Y.Z.zip     pacote completo (primeira instalação)
#   AURIX-RX-update.zip     só o que muda (o launcher baixa este para se atualizar)
#
# Uso:
#   .\scripts\montar_release.ps1 -Repo usuario/AURIX-RX -Launcher <AURIX Launcher.exe> -Jogo <programa do jogo> -Base <pasta da release da camada>
#
# -Base é uma pasta da release oficial da camada (a que tem bin\shader-replace, as DLLs do
# Visual C++, VERSION e LICENSE). Nada do jogo entra nos zips, nem launcher.ini, saves ou cache
# de quem joga.
param(
    [string]$Repo = "",
    [Parameter(Mandatory)] [string]$Launcher,
    [Parameter(Mandatory)] [string]$Jogo,
    [Parameter(Mandatory)] [string]$Base,
    # Os shaders de substituição compilados com este programa do jogo (target\shader-replace do build):
    # vão para bin\shader-replace-aurix, que o launcher prefere. Sem ele, os da camada.
    [string]$Shaders = "",
    [string]$Saida = (Join-Path $PSScriptRoot "..\dist")
)
$ErrorActionPreference = "Stop"
if ($Repo -and $Repo -notmatch '^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$') { throw "Repo deve ser usuario/nome" }
$Raiz = Resolve-Path (Join-Path $PSScriptRoot "..")
$Versao = (Select-String -Path (Join-Path $Raiz "launcher\Cargo.toml") -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value

$Saida = New-Item -ItemType Directory -Force $Saida
$Tmp = Join-Path $Saida "_montagem"
if (Test-Path $Tmp) { Remove-Item -Recurse -Force $Tmp }
$Pasta = New-Item -ItemType Directory -Force (Join-Path $Tmp "AURIX-RX")
New-Item -ItemType Directory -Force (Join-Path $Pasta "bin") | Out-Null

Copy-Item $Launcher (Join-Path $Pasta "AURIX Launcher.exe")
# O programa do jogo vai com o nome do AURIX (janela, barra de tarefas e Gerenciador de Tarefas).
Copy-Item $Jogo (Join-Path $Pasta "bin\aurix.exe")
foreach ($d in "msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll") {
    $f = Join-Path $Base "bin\$d"; if (Test-Path $f) { Copy-Item $f (Join-Path $Pasta "bin") }
}
$f = Join-Path $Base "vcruntime140.dll"; if (Test-Path $f) { Copy-Item $f $Pasta }
if ($Shaders) {
    Copy-Item -Recurse $Shaders (Join-Path $Pasta "bin\shader-replace-aurix")
} else {
    Copy-Item -Recurse (Join-Path $Base "bin\shader-replace") (Join-Path $Pasta "bin\shader-replace")
}
foreach ($a in "VERSION") {
    $f = Join-Path $Base $a; if (Test-Path $f) { Copy-Item $f $Pasta }
}
# O exemplo de controles do AURIX (com os nomes AURIX_ das variáveis).
Copy-Item (Join-Path $Raiz "config\controls.example.ini") $Pasta
Copy-Item (Join-Path $Raiz "LICENSE") $Pasta
Copy-Item (Join-Path $Raiz "NOTICE") $Pasta
Copy-Item (Join-Path $Raiz "LEIA-ME.txt") $Pasta
Copy-Item (Join-Path $Raiz "README.txt") $Pasta
if ($Repo) { Set-Content -Path (Join-Path $Pasta "update.txt") -Value "# De onde o launcher baixa as versões novas`r`n$Repo" -Encoding utf8 }

# Atualização: tudo o que está acima, sem configuração de quem joga.
$Update = Join-Path $Saida "AURIX-RX-update.zip"
if (Test-Path $Update) { Remove-Item $Update }
# Sem o vcruntime140.dll da raiz: o launcher aberto o usa, e o Windows não deixa trocá-lo.
$Itens = Get-ChildItem $Pasta | Where-Object Name -ne "vcruntime140.dll" | ForEach-Object Name
tar.exe -a -cf $Update -C $Pasta @Itens
if ($LASTEXITCODE) { throw "tar falhou" }

# Completo: o mesmo, dentro de uma pasta AURIX-RX. Sem launcher.ini: numa pasta nova o launcher
# começa com os padrões dele, e quem extrai o zip por cima de uma instalação mantém as próprias
# escolhas.
$Full = Join-Path $Saida "AURIX-RX-v$Versao.zip"
if (Test-Path $Full) { Remove-Item $Full }
tar.exe -a -cf $Full -C $Tmp AURIX-RX
if ($LASTEXITCODE) { throw "tar falhou" }

Remove-Item -Recurse -Force $Tmp
Get-Item $Full, $Update | Select-Object Name, @{n = "MB"; e = { [math]::Round($_.Length / 1MB, 1) } }
"Release: crie a tag v$Versao em https://github.com/$Repo/releases/new e anexe os dois zips."
