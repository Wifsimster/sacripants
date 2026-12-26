# Installe le jeu pour de vrai, sans fenêtre, vérifie que chaque chose est à sa place, puis le supprime et vérifie qu'il ne reste rien.
param([string]$Msi, [string]$Version)
$ErrorActionPreference = 'Stop'
$msi = (Resolve-Path $Msi).Path
$dossier = Join-Path $env:LOCALAPPDATA 'Programs\Sacripants'
$raccourcis = 'Programs', 'Desktop' | ForEach-Object { Join-Path ([Environment]::GetFolderPath($_)) 'Sacripants !.lnk' }
$fiche = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Sacripants'

function Invoke-Msi([string]$Geste) {
  $journal = Join-Path ([IO.Path]::GetTempPath()) 'sacripants-installateur.log'
  $p = Start-Process msiexec.exe -ArgumentList "$Geste `"$msi`" /qn /norestart /l*v `"$journal`"" -Wait -PassThru
  if ($p.ExitCode -ne 0) { Get-Content $journal | Select-Object -Last 60; throw "msiexec $Geste s'arrête avec le code $($p.ExitCode)." }
}
function Assert([bool]$Vrai, [string]$Sinon) { if (-not $Vrai) { throw $Sinon } }

# Sur le poste de quelqu'un qui joue, on n'efface pas son jeu.
if ((Test-Path $fiche) -or (Test-Path $dossier)) { throw "Le jeu est déjà installé dans $dossier : essai refusé." }

Invoke-Msi '/i'
try {
  $jeu = Get-Item "$dossier\Sacripants.exe"
  Assert ($jeu.VersionInfo.ProductVersion -eq $Version) "Le programme installé dit $($jeu.VersionInfo.ProductVersion), pas $Version."
  Assert (Test-Path "$dossier\LISEZ-MOI.txt") 'Les textes manquent.'
  foreach ($r in $raccourcis) {
    Assert (Test-Path $r) "Raccourci absent : $r"
    $cible = (New-Object -ComObject WScript.Shell).CreateShortcut($r).TargetPath
    Assert ($cible -eq $jeu.FullName) "Le raccourci mène à $cible."
  }
  $dit = Get-ItemProperty $fiche
  Assert ($dit.DisplayName -eq 'Sacripants !' -and $dit.DisplayVersion -eq $Version) "Windows affiche « $($dit.DisplayName) » $($dit.DisplayVersion)."
  Assert ($dit.UninstallString -match '^MsiExec\.exe /X\{[0-9A-F-]{36}\}$') "Windows supprimerait le jeu par « $($dit.UninstallString) »."
  # Ce que laisse une mise à jour : l'ancien programme, un texte de plus.
  'ancien' | Set-Content "$dossier\Sacripants.exe.0.0.1.ancien"
  'texte' | Set-Content "$dossier\NOUVEAU.txt"
} finally { Invoke-Msi '/x' }

Assert (-not (Test-Path $dossier)) "Il reste quelque chose dans ${dossier} : $((Get-ChildItem $dossier -ErrorAction SilentlyContinue).Name)"
foreach ($r in $raccourcis) { Assert (-not (Test-Path $r)) "Raccourci oublié : $r" }
Assert (-not (Test-Path $fiche)) 'Windows croit le jeu encore installé.'
"L'installateur pose le jeu à sa place, et tout s'enlève."
