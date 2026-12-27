$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --locked --release
if ($LASTEXITCODE) { throw 'Derleme basarisiz.' }
New-Item -ItemType Directory -Force dist | Out-Null
$archive = 'target/ff.zip'
if (!(Test-Path $archive)) {
    Invoke-WebRequest -UseBasicParsing 'https://files.pythonhosted.org/packages/2c/c6/fa760e12a2483469e2bf5058c5faff664acf66cadb4df2ad6205b016a73d/imageio_ffmpeg-0.6.0-py3-none-win_amd64.whl' -OutFile $archive
}
if ((Get-FileHash $archive).Hash -ne '02fa47c83703c37df6bfe4896aab339013f62bf02c5ebf2dce6da56af04ffc0a') { throw 'SHA256 hatasi' }
Expand-Archive $archive target/ff -Force
Copy-Item target/ff/imageio_ffmpeg/binaries/*.exe dist/ffmpeg.exe
Copy-Item target/release/videokucult.exe dist/
Copy-Item README.md dist/
$files = 'dist/videokucult.exe','dist/ffmpeg.exe','dist/GPL-3.0.txt','dist/README.md'
$size = (Get-Item $files | Measure-Object Length -Sum).Sum
if ($size -ge 100000000) { throw '100 MB limit exceeded' }
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName System.IO.Compression
$zip = [IO.Compression.ZipFile]::Open((Join-Path $PSScriptRoot "target/bundle.zip"), [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($file in $files) {
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, (Resolve-Path $file).Path, (Split-Path $file -Leaf)) | Out-Null
    }
} finally { $zip.Dispose() }
Move-Item target/bundle.zip VideoKucult.zip -Force
Write-Output "Total: $size bytes"
