$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Set-Location -LiteralPath $repoRoot
$runRoot = if ($env:STUDIO_VERIFY_OUT) {
    $env:STUDIO_VERIFY_OUT
} else {
    Join-Path ([System.IO.Path]::GetTempPath()) ('pinora-studio-verify-' + [Guid]::NewGuid().ToString('N'))
}
New-Item -ItemType Directory -Force $runRoot | Out-Null
function Check-NativeExit { if ($LASTEXITCODE -ne 0) { throw "Command failed with exit $LASTEXITCODE; see $runRoot" } }

bun run test *> (Join-Path $runRoot 'frontend-tests.txt')
Check-NativeExit
bun run check:versions *> (Join-Path $runRoot 'versions.txt')
Check-NativeExit
$frontend = Join-Path $runRoot 'frontend'
bun run build -- --outDir $frontend *> (Join-Path $runRoot 'frontend-build.txt')
Check-NativeExit

$priorConfig = $env:TAURI_CONFIG
$priorIncremental = $env:CARGO_INCREMENTAL
try {
    $env:TAURI_CONFIG = @{build=@{frontendDist=$frontend}} | ConvertTo-Json -Compress
    $env:CARGO_INCREMENTAL = '0'
    cargo fmt --manifest-path src-tauri/Cargo.toml -- --check *> (Join-Path $runRoot 'format.txt')
    Check-NativeExit
    cargo build --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native --features custom-protocol *> (Join-Path $runRoot 'native-build.txt')
    Check-NativeExit
    cargo test --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native --features custom-protocol *> (Join-Path $runRoot 'native-tests.txt')
    Check-NativeExit
    cargo clippy --offline --manifest-path src-tauri/Cargo.toml --target-dir test/build/native --all-targets --features custom-protocol -- -D warnings *> (Join-Path $runRoot 'clippy.txt')
    Check-NativeExit
} finally {
    $env:TAURI_CONFIG = $priorConfig
    $env:CARGO_INCREMENTAL = $priorIncremental
}
Write-Output "Verification passed. Evidence: $runRoot"
