param([switch]$GitHub)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --locked --release
if ($LASTEXITCODE) { throw 'Derleme basarisiz.' }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item ffmpeg-kur.cmd dist/
if (!(Test-Path dist/ffmpeg.exe)) {
    & ./dist/ffmpeg-kur.cmd
    if ($LASTEXITCODE) { throw 'FFmpeg kurulamadi.' }
}
Copy-Item target/release/videokucult.exe dist/
Copy-Item README.md dist/
$files = 'dist/videokucult.exe','dist/GPL-3.0.txt','dist/README.md'
if ($GitHub) {
    $files += 'dist/ffmpeg-kur.cmd'
    $name = 'VideoKucult-Windows-x64.zip'
} else {
    $name = 'VideoKucult.zip'
}
$size = (Get-Item ($files + 'dist/ffmpeg.exe') | Measure-Object Length -Sum).Sum
if ($size -ge 100000000) { throw '100 MB limit exceeded' }
if (!$GitHub) { $files += 'dist/ffmpeg.exe' }
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName System.IO.Compression
$bundle = Join-Path $PSScriptRoot "target/$name"
if (Test-Path $bundle) { Remove-Item $bundle }
$zip = [IO.Compression.ZipFile]::Open($bundle, [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($file in $files) {
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, (Resolve-Path $file).Path, (Split-Path $file -Leaf)) | Out-Null
    }
} finally { $zip.Dispose() }
Move-Item $bundle $name -Force
if ($GitHub) {
    $hash = ([BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([IO.File]::ReadAllBytes((Resolve-Path $name).Path)))).Replace('-','').ToLowerInvariant()
    Set-Content -Encoding ascii -Path "$name.sha256" -Value "$hash  $name"
}
Write-Output "Total with FFmpeg: $size bytes"
