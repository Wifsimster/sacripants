# Fait l'installateur à partir du dossier du jeu. Il faut WiX : `dotnet tool install --global wix --version 5.0.2`.
param([string]$Jeu, [string]$Version, [string]$Sortie, [string]$Wix = 'wix')
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$jeu = (Resolve-Path $Jeu).Path
$depot = (Resolve-Path "$PSScriptRoot/../../..").Path
$dit = (Get-Item "$jeu/Sacripants.exe").VersionInfo.ProductVersion
if ($dit -ne $Version) { throw "Le programme dit $dit, pas $Version." }
$poids = [int]((Get-ChildItem $jeu -Recurse -File | Measure-Object Length -Sum).Sum / 1KB)
$sortie = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Sortie)
$ui, $util = 'WixToolset.UI.wixext', 'WixToolset.Util.wixext'
# WiX range ses extensions dans le dossier courant : autant que ce soit celui des compilations.
New-Item -ItemType Directory -Force "$depot/target/installateur" | Out-Null
Push-Location "$depot/target/installateur"
try {
  & $Wix extension add "$ui/5.0.2" "$util/5.0.2"
  & $Wix build "$PSScriptRoot/Sacripants.wxs" -loc "$PSScriptRoot/fr.wxl" -culture fr-FR -ext $ui -ext $util -arch x64 -d "Version=$Version" -d "Poids=$poids" -bindpath "jeu=$jeu" -bindpath "depot=$depot" -pdbtype none -out $sortie
} finally { Pop-Location }
"$sortie : $([math]::Round((Get-Item $sortie).Length / 1MB)) Mo"
