# Rappel discret sur une machine jetable : Diwall ne doit s'afficher que s'il
# a quelque chose à montrer. Lancé par ci.yml après ouvrir.ps1. Écrit dans le
# dossier de données et crée la vraie tâche planifiée, retirée à la fin.
param([Parameter(Mandatory)][string]$Exe)
$ErrorActionPreference = 'Stop'

if ($env:DIWALL_TESTS_REELS -ne '1') { throw "réservé à la CI" }
$Exe = (Resolve-Path $Exe).Path
$donnees = "$env:LOCALAPPDATA/Diwall"
$journal = "$donnees/journal/diwall.log"
$reglage = "$donnees/rappel.json"
$tache = "\Diwall\Diwall – rappel d'analyse"
Remove-Item "$donnees/historique" -Recurse -ErrorAction SilentlyContinue

function Analyses { @(Get-ChildItem "$donnees/historique/scan-*.json" -ErrorAction SilentlyContinue) }
function Regler([string]$json) { [IO.File]::WriteAllText($reglage, $json) }

# Lance Diwall comme la tâche ; rend 'fermé' ou 'fenêtre'.
function Lancer {
    Remove-Item $journal -ErrorAction SilentlyContinue
    $debut = Get-Date
    $p = Start-Process $Exe -ArgumentList '--rappel-discret' -PassThru
    do { Start-Sleep -Milliseconds 500; $p.Refresh() } until ($p.HasExited -or $p.MainWindowHandle -ne 0 -or (Get-Date) -gt $debut.AddSeconds(90))
    $duree = [int]((Get-Date) - $debut).TotalSeconds
    if ($p.HasExited) {
        if ($p.ExitCode -ne 0) { throw "code $($p.ExitCode)" }
        Write-Host "  fermé après $duree s"
        return 'fermé'
    }
    if ($p.MainWindowHandle -eq 0) { Stop-Process -Id $p.Id -Force; throw "ni fermé ni affiché après 90 s" }
    Start-Sleep 5
    Get-Content $journal | Write-Host
    Stop-Process -Id $p.Id
    $p.WaitForExit(10000) | Out-Null
    return 'fenêtre'
}

function Verifier([string]$cas, [string]$attendu, [int]$analyses) {
    Write-Host $cas
    $obtenu = Lancer
    $n = (Analyses).Count
    if ($obtenu -ne $attendu -or $n -ne $analyses) { throw "$cas : $obtenu, $n analyse(s) ; attendu : $attendu, $analyses" }
}

try {
    Regler '{"actif":false}'
    Verifier 'Rappel désactivé' 'fermé' 0

    Regler '{"actif":true,"frequence":"discrete"}'
    Verifier 'Première analyse' 'fenêtre' 1
    if (-not (Select-String $journal -Pattern 'première analyse' -Quiet)) { throw "raison absente du journal" }

    # Créée par Diwall au lancement, puisque le rappel est activé.
    $xml = (schtasks /Query /TN $tache /XML) -join "`n"
    foreach ($m in 'LogonTrigger', 'SessionUnlock', '--rappel-discret') {
        if ($xml -notmatch $m) { throw "tâche sans $m" }
    }

    Verifier 'Déverrouillage le même jour' 'fermé' 1

    # Huit jours plus tard, rien de nouveau.
    $scan = (Analyses)[0]
    $avant = [DateTimeOffset]::UtcNow.AddDays(-8).ToUnixTimeMilliseconds()
    Rename-Item $scan.FullName ("scan-{0:D16}.json" -f $avant)
    $r = Get-Content $reglage -Raw | ConvertFrom-Json
    $r.pasAvantUnixMs = $null
    Regler ($r | ConvertTo-Json)
    Verifier 'Huit jours plus tard, rien de nouveau' 'fermé' 2
}
finally {
    schtasks /Delete /TN $tache /F 2>$null
    Remove-Item $reglage -ErrorAction SilentlyContinue
}
exit 0
