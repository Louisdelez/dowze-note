<#
Paquets Windows d'Encre : installeur Velopack (Setup.exe, par utilisateur, sans droits
administrateur, mises à jour) et MSIX pour le Microsoft Store.

  pwsh packaging/windows/package.ps1 [-Arch x64|arm64] [-Out dist\windows] [-SkipMsix] [-SkipVelopack]

Prérequis : Rust (cible x86_64-pc-windows-msvc ou aarch64-pc-windows-msvc), Visual Studio
Build Tools, `dotnet tool install -g vpk`, Windows SDK (makeappx.exe, signtool.exe) pour MSIX.

Variables (aucun secret dans le dépôt) :
  ENCRE_CHANNEL            stable (défaut) | beta → canal Velopack win | win-beta
  ENCRE_WIN_SIGN_PARAMS    paramètres signtool pour vpk, par ex.
                           '/fd sha256 /tr http://timestamp.digicert.com /td sha256 /sha1 <empreinte>'
                           (sans elle : binaires non signés → SmartScreen avertit)
  ENCRE_WIN_TRUSTED_SIGN   fichier de métadonnées Azure Trusted Signing (remplace le précédent)
  ENCRE_MSIX_PUBLISHER     sujet du certificat Store, ex. 'CN=XXXXXXXX-XXXX-…' (Partner Center)
  ENCRE_MSIX_IDENTITY      nom d'identité du paquet Store (Partner Center), défaut 'Encre.Encre'
  ENCRE_MSIX_CERT / ENCRE_MSIX_CERT_PASSWORD
                           .pfx pour signer le MSIX hors Store (tests de chargement latéral) ;
                           le Store re-signe lui-même les paquets soumis.
#>
param(
  [ValidateSet('x64', 'arm64')] [string]$Arch = 'x64',
  [string]$Out = '',
  [switch]$SkipMsix,
  [switch]$SkipVelopack
)
$ErrorActionPreference = 'Stop'
$App = Resolve-Path (Join-Path $PSScriptRoot '..\..')            # apps/encre-desktop
$Root = Resolve-Path (Join-Path $App '..\..')
if (-not $Out) { $Out = Join-Path $Root 'dist\windows' }
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Channel = if ($env:ENCRE_CHANNEL) { $env:ENCRE_CHANNEL } else { 'stable' }
$VChan = switch ($Channel) { 'stable' { 'win' } 'beta' { 'win-beta' } default { throw "canal inconnu : $Channel" } }
$Version = (Select-String -Path (Join-Path $App 'Cargo.toml') -Pattern '^version\s*=\s*"(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$Target = if ($Arch -eq 'x64') { 'x86_64-pc-windows-msvc' } else { 'aarch64-pc-windows-msvc' }
$Pdfium = if ($Arch -eq 'x64') { 'win-x64' } else { 'win-arm64' }

# 1. Binaire
Push-Location $App
cargo build --release --target $Target --target-dir (Join-Path $App 'target')
Pop-Location
$Exe = Join-Path $App "target\$Target\release\encre.exe"

# 2. Dossier à empaqueter : encre.exe, pdfium.dll (à côté de l'exe, cf. README), icône.
$Stage = Join-Path $Out "stage-$Arch"
Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Stage | Out-Null
Copy-Item $Exe $Stage
$PdfiumDll = Join-Path $Root "engine\crates\nb-pdf\vendor\pdfium\$Pdfium\bin\pdfium.dll"
if (-not (Test-Path $PdfiumDll)) { bash (Join-Path $Root 'engine/crates/nb-pdf/scripts/fetch-pdfium.sh') $Pdfium }
Copy-Item $PdfiumDll $Stage
$Icon = Join-Path $Root 'apps\encre\icons\icon.ico'

# 3. Velopack : Setup.exe (installation par utilisateur dans %LocalAppData%\Encre, raccourcis
#    avec AUMID, entrée « Applications installées »), *-full.nupkg, releases.win.json.
if (-not $SkipVelopack) {
  $Releases = Join-Path $Out 'releases'
  $vpkArgs = @('pack', '--packId', 'Encre', '--packVersion', $Version, '--packDir', $Stage,
               '--mainExe', 'encre.exe', '--packTitle', 'Encre', '--packAuthors', 'Encre',
               '--icon', $Icon, '--channel', $VChan, '--outputDir', $Releases,
               '--shortcuts', 'Desktop,StartMenuRoot', '--runtime', "win-$Arch", '--skip-updates')
  if ($env:ENCRE_WIN_TRUSTED_SIGN) { $vpkArgs += @('--azureTrustedSignFile', $env:ENCRE_WIN_TRUSTED_SIGN) }
  elseif ($env:ENCRE_WIN_SIGN_PARAMS) { $vpkArgs += @('--signParams', $env:ENCRE_WIN_SIGN_PARAMS) }
  vpk @vpkArgs
  if ($LASTEXITCODE) { throw "vpk pack a échoué ($LASTEXITCODE)" }
}

# 4. MSIX (Microsoft Store) : mises à jour par le Store, pas par Velopack (l'app voit
#    UpdateStatus::NotInstalled et masque l'élément de menu). Protocole encre:, type .ntb et
#    tâche de démarrage déclarés dans le manifeste.
if (-not $SkipMsix) {
  $Msix = Join-Path $Out "msix-$Arch"
  Remove-Item -Recurse -Force $Msix -ErrorAction SilentlyContinue
  New-Item -ItemType Directory -Force -Path (Join-Path $Msix 'Assets') | Out-Null
  Copy-Item (Join-Path $Stage '*') $Msix
  $Icons = Join-Path $Root 'apps\encre\icons'
  Copy-Item (Join-Path $Icons 'icon-64.png')  (Join-Path $Msix 'Assets\Square44x44Logo.png')
  Copy-Item (Join-Path $Icons 'icon-256.png') (Join-Path $Msix 'Assets\Square150x150Logo.png')
  Copy-Item (Join-Path $Icons 'icon-64.png')  (Join-Path $Msix 'Assets\StoreLogo.png')
  $Publisher = if ($env:ENCRE_MSIX_PUBLISHER) { $env:ENCRE_MSIX_PUBLISHER } else { 'CN=Encre Dev' }
  $Identity = if ($env:ENCRE_MSIX_IDENTITY) { $env:ENCRE_MSIX_IDENTITY } else { 'Encre.Encre' }
  # MSIX exige une version à 4 nombres, le dernier à 0 pour le Store.
  $MsixVersion = (($Version -split '[-+]')[0] + '.0')
  (Get-Content (Join-Path $PSScriptRoot 'AppxManifest.xml') -Raw) `
    -replace '\$IDENTITY\$', $Identity -replace '\$PUBLISHER\$', $Publisher `
    -replace '\$VERSION\$', $MsixVersion -replace '\$ARCH\$', $Arch |
    Set-Content -Encoding utf8 (Join-Path $Msix 'AppxManifest.xml')
  $Package = Join-Path $Out "Encre-$Version-$Arch.msix"
  makeappx pack /o /d $Msix /p $Package
  if ($LASTEXITCODE) { throw "makeappx a échoué ($LASTEXITCODE)" }
  if ($env:ENCRE_MSIX_CERT) {
    signtool sign /fd sha256 /f $env:ENCRE_MSIX_CERT /p $env:ENCRE_MSIX_CERT_PASSWORD $Package
    if ($LASTEXITCODE) { throw "signtool a échoué ($LASTEXITCODE)" }
  }
  Write-Host "→ $Package"
}
Write-Host "→ $Out"
