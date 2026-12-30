# Ouvre un exe de Diwall sur une machine jetable et vérifie que sa fenêtre
# apparaît, avec les données et les rapports de plantage de WebView2 dans le
# dossier de Diwall. En cas d'échec, affiche de quoi comprendre : journal,
# DLL chargées, boîtes d'erreur de Windows. Lancé par ci.yml.
param([Parameter(Mandatory)][string]$Exe)

$Exe = (Resolve-Path $Exe).Path
$donnees = "$env:LOCALAPPDATA/Diwall"
$journal = "$donnees/journal/diwall.log"
$debut = Get-Date
Remove-Item $journal -ErrorAction SilentlyContinue
$p = Start-Process $Exe -PassThru

function Echouer([string]$raison) {
    "--- journal"
    Get-Content $journal -ErrorAction SilentlyContinue
    "--- DLL chargées hors du dossier de Windows"
    $p.Refresh()
    if (-not $p.HasExited) {
        "{0} DLL en tout" -f $p.Modules.Count
        $p.Modules | Where-Object FileName -NotLike "$env:SystemRoot\*" | ForEach-Object FileName
        "dernières : " + (($p.Modules | Select-Object -Last 15 | ForEach-Object ModuleName) -join ", ")
        "--- fils"
        $p.Threads | ForEach-Object { "{0} {1} {2}" -f $_.Id, $_.ThreadState, $_.WaitReason }
    }
    "--- processus de WebView2"
    Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | ForEach-Object CommandLine
    "--- boîtes d'erreur et plantages relevés par Windows"
    Get-WinEvent -FilterHashtable @{ LogName = 'System', 'Application'; StartTime = $debut } -ErrorAction SilentlyContinue |
        Where-Object { $_.Id -in 26, 1000, 1001, 1002 } | ForEach-Object Message
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
    throw $raison
}

do { Start-Sleep 1; $p.Refresh() } until ($p.HasExited -or $p.MainWindowHandle -ne 0 -or (Get-Date) -gt $debut.AddSeconds(60))
if ($p.HasExited) { Echouer "Diwall s'est fermé, code $($p.ExitCode)" }
if ($p.MainWindowHandle -eq 0) { Echouer "aucune fenêtre après 60 s" }
Start-Sleep 5
$p.Refresh()
if ($p.HasExited) { Echouer "Diwall s'est fermé après l'ouverture, code $($p.ExitCode)" }
"Fenêtre ouverte : $($p.MainWindowTitle)"
$lignes = Get-Content $journal -ErrorAction SilentlyContinue
if ($lignes -match 'environnement WebView2 refusé') { Echouer "rapports de plantage de WebView2 non réglés" }
if (-not (Test-Path "$donnees/webview/EBWebView")) { Echouer "données de WebView2 hors du dossier de Diwall" }
$lignes
Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object CommandLine -Match 'crashpad-handler' | ForEach-Object CommandLine
Stop-Process -Id $p.Id
$p.WaitForExit(10000) | Out-Null
