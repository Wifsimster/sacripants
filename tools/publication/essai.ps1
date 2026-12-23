# Lance le jeu compilé et lui fait jouer quelques secondes, comme quelqu'un le ferait : menu, départ, balade.
# Échoue s'il s'arrête tout seul, s'il annonce une autre version, ou s'il ne rend pas les images demandées.
param([string]$Exe, [string]$Version, [string]$Dossier = 'essai', [int]$Max = 600)
$ErrorActionPreference = 'Stop'
$jeu = Get-Item $Exe
if ($Version -and $jeu.VersionInfo.ProductVersion -ne $Version) { throw "Le programme dit $($jeu.VersionInfo.ProductVersion), pas $Version." }

New-Item -ItemType Directory -Force "$Dossier/sacripants" | Out-Null
$ici = (Resolve-Path $Dossier).Path
'{"name":"Essai","music":0,"sounds":0,"image":0,"updates":false}' | Set-Content "$ici/sacripants/reglages.json"
$env:APPDATA = $ici; $env:USERPROFILE = $ici; $env:RUST_LOG = 'info,wgpu=error,naga=warn,iroh=warn'
$script = 'attend 4; photo menu; attend 1; tape Entree; pret; journee 12; attend 4; tiens W 2; attend 1; photo village'
$p = Start-Process $jeu.FullName -PassThru -WorkingDirectory $ici -ArgumentList '--script', "`"$script`"" -RedirectStandardError "$ici/err.txt" -RedirectStandardOutput "$ici/out.txt"
$fini = $p.WaitForExit($Max * 1000)
if (-not $fini) { $p.Kill() }
Get-Content "$ici/err.txt", "$ici/out.txt" | Select-Object -Last 60
if (-not $fini) { throw "Le jeu n'a pas fini son essai en $Max secondes." }
if ($p.ExitCode -ne 0) { throw "Le jeu s'est arrêté avec le code $($p.ExitCode)." }
foreach ($photo in 'menu', 'village') {
  $f = Get-Item "$ici/captures/$photo.png"
  if ($f.Length -lt 100KB) { throw "L'image « $photo » est presque vide ($($f.Length) octets)." }
}
'Le jeu démarre, joue et se ferme proprement.'
