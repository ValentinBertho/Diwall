# Mesure sur une machine jetable de la CI : ce que lit Diwall en
# administrateur, puis avec un compte standard créé pour l'essai.
param([Parameter(Mandatory)][string]$Essai)
$ErrorActionPreference = 'Stop'
if ($env:DIWALL_TESTS_REELS -ne '1') { throw 'réservé à la CI' }

$dossier = 'C:\EssaiDiwall'
New-Item -ItemType Directory $dossier -Force | Out-Null
Copy-Item $Essai "$dossier\essai.exe"
Copy-Item C:\Windows\System32\where.exe "$dossier\cible.exe"

$mdp = 'Aa1!' + [guid]::NewGuid().ToString('N')
$sur = ConvertTo-SecureString $mdp -AsPlainText -Force
New-LocalUser EssaiStandard -Password $sur | Out-Null
$groupe = (Get-LocalGroup -SID 'S-1-5-32-545').Name
if (-not (Get-LocalGroupMember $groupe | Where-Object Name -like '*\EssaiStandard')) {
  Add-LocalGroupMember $groupe -Member EssaiStandard
}
$identite = [pscredential]::new("$env:COMPUTERNAME\EssaiStandard", $sur)

# Tâches créées par l'administrateur : pour le système, et pour tous.
schtasks /create /f /tn EssaiSysteme /ru SYSTEM /sc onstart /tr "$dossier\cible.exe" | Out-Null
schtasks /create /f /tn EssaiTous /ru $groupe /sc onlogon /tr "$dossier\cible.exe" | Out-Null

@'
$ErrorActionPreference = 'Continue'
"== $(whoami /groups | Select-String 'S-1-16-')"
"-- droits du dossier des tâches"
icacls C:\Windows\System32\Tasks
"-- fichiers visibles"
$e = @(); $f = @(Get-ChildItem C:\Windows\System32\Tasks -Recurse -File -ErrorAction SilentlyContinue -ErrorVariable e)
$lus = 0; foreach ($x in $f) { try { [IO.File]::OpenRead($x.FullName).Dispose(); $lus++ } catch {} }
"listés $($f.Count), ouverts $lus, refus $($e.Count)"
foreach ($n in 'EssaiSysteme','EssaiTous','EssaiUtilisateur') { try { [IO.File]::OpenRead("C:\Windows\System32\Tasks\$n").Dispose(); "$n : fichier lisible" } catch { "$n : $($_.Exception.InnerException.GetType().Name)" } }
"-- planificateur"
$t = @(Get-ScheduledTask -ErrorAction SilentlyContinue)
"tâches vues $($t.Count), hors Microsoft $(@($t | Where-Object TaskPath -notlike '\Microsoft\*').Count) : $(($t | Where-Object TaskPath -notlike '\Microsoft\*').TaskName -join ', ')"
"-- registre"
foreach ($c in 'HKLM\SOFTWARE\Microsoft\Windows Defender\Exclusions\Paths','HKLM\SOFTWARE\Policies\Microsoft\Windows Defender\Exclusions','HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\TaskCache\Tasks') { $r = reg query $c 2>&1; "$c : code $LASTEXITCODE, $(@($r).Count) lignes, $($r | Select-Object -First 1)" }
"-- Diwall"
$env:DIWALL_TESTS_REELS = '1'
& C:\EssaiDiwall\essai.exe --ignored --nocapture 2>&1 | ForEach-Object { "$_" }
'@ | Set-Content "$dossier\releve.ps1" -Encoding utf8BOM

"######## ADMINISTRATEUR"
powershell -NoProfile -ExecutionPolicy Bypass -File "$dossier\releve.ps1"

function Lancer($argument) {
  $p = Start-Process powershell -Credential $identite -LoadUserProfile -WorkingDirectory $dossier -Wait -PassThru `
    -ArgumentList $argument -RedirectStandardOutput "$dossier\sortie.txt" -RedirectStandardError "$dossier\erreur.txt"
  Get-Content "$dossier\sortie.txt", "$dossier\erreur.txt"
  "code $($p.ExitCode)"
}
"######## COMPTE STANDARD"
Lancer "-NoProfile -Command schtasks /create /f /tn EssaiUtilisateur /sc daily /tr $dossier\cible.exe"
Lancer "-NoProfile -ExecutionPolicy Bypass -File $dossier\releve.ps1"
