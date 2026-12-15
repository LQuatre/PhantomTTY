# Phantom Automatic Upstream Updater
# Checks gelenmedya/inalterm GitHub releases, merges upstream fixes/updates into the Phantom branch
# while keeping Phantom's identity & customizations, rebuilds Release, repacks Phantom-win-Setup.exe,
# and applies the update cleanly when Phantom is idle.

param(
    [switch]$Force,
    [string]$ProjectDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
)

$ErrorActionPreference = "Stop"
$projDir = (Resolve-Path $ProjectDir).Path
$configDir = Join-Path $env:APPDATA "phantom"
$stateFile = Join-Path $configDir "upstream_version.txt"
$logFile = Join-Path $configDir "updater.log"

New-Item -ItemType Directory -Force -Path $configDir | Out-Null

function Write-Log([string]$msg) {
    $ts = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss")
    Add-Content -Path $logFile -Value "[$ts] $msg" -Encoding utf8
}

try {
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/gelenmedya/inalterm/releases/latest" -TimeoutSec 15
    $latestTag = [string]$rel.tag_name
    if ([string]::IsNullOrWhiteSpace($latestTag)) {
        exit 0
    }
    $latestVer = $latestTag.TrimStart("v")

    $currentTag = if (Test-Path $stateFile) { (Get-Content $stateFile -Raw).Trim() } else { "v0.1.3" }

    if (-not $Force -and $latestTag -eq $currentTag) {
        # Already up to date -> exit immediately (0 CPU / 0 RAM)
        exit 0
    }

    Write-Log "New upstream inalterm release detected: $latestTag (current: $currentTag). Starting sync..."

    Set-Location $projDir
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.dotnet\tools;$env:PATH"

    # Fetch upstream tags
    git fetch upstream --tags 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        Write-Log "git fetch upstream failed; aborting."
        exit 1
    }

    # Try clean merge keeping Phantom's customizations on conflict (-X ours for Phantom branding files)
    git merge $latestTag --no-edit -X ours 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        Write-Log "Merge conflict with $latestTag; aborting merge to preserve working Phantom build."
        git merge --abort 2>&1 | Out-Null
        exit 1
    }

    Write-Log "Merged $latestTag cleanly. Building Phantom Release..."
    cargo build --release -p inalterm 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        Write-Log "cargo build failed after merging $latestTag; reverting to previous commit."
        git reset --hard HEAD~1 2>&1 | Out-Null
        exit 1
    }

    # Package new Phantom-win-Setup.exe with Velopack
    $stage = Join-Path $projDir "dist\publish"
    $outDir = Join-Path $projDir "dist\Releases"
    Remove-Item (Join-Path $projDir "dist") -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $stage, $outDir | Out-Null
    Copy-Item "$projDir\target\release\phantom.exe", "$projDir\target\release\conpty.dll", "$projDir\target\release\OpenConsole.exe", "$projDir\LICENSE" $stage

    vpk pack `
        -u Phantom `
        -v $latestVer `
        -r win-x64 `
        -p $stage `
        -e phantom.exe `
        --packTitle "Phantom" `
        --packAuthors "Lucas" `
        -i "$projDir\crates\inalterm\assets\inalterm.ico" `
        -o $outDir 2>&1 | Out-Null

    if ($LASTEXITCODE -ne 0) {
        Write-Log "vpk pack failed for $latestVer."
        exit 1
    }

    $setup = Join-Path $outDir "Phantom-win-Setup.exe"
    Copy-Item $setup (Join-Path $env:USERPROFILE "Downloads\Phantom-win-Setup.exe") -Force

    # Push merged branch to LQuatre/PhantomTTY if credentials are cached
    git push origin main 2>&1 | Out-Null

    # Wait briefly if Phantom is running? Only install silently if no Phantom window is currently active,
    # otherwise leave Setup.exe ready and retry next run so we never kill the user's open shells.
    if (-not (Get-Process -Name "phantom" -ErrorAction SilentlyContinue)) {
        Start-Process -FilePath $setup -ArgumentList "--silent" -Wait
        Set-Content -Path $stateFile -Value $latestTag -Encoding utf8
        Write-Log "Successfully updated Phantom to upstream $latestTag and installed silently."
    } else {
        Write-Log "Phantom is currently open; built $setup for $latestTag and will apply automatically once closed."
    }
} catch {
    Write-Log "Updater error: $($_.Exception.Message)"
    exit 1
}
