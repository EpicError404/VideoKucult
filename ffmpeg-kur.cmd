@echo off
setlocal
pushd "%~dp0" || exit /b 1
if exist ffmpeg.exe (
  echo ffmpeg.exe zaten mevcut. Degistirilmedi.
  popd
  exit /b 0
)
echo FFmpeg 7.1 PyPI uzerinden indiriliyor ve SHA-256 ile dogrulaniyor...
powershell.exe -NoProfile -NonInteractive -Command ^
  "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue';" ^
  "$archive = [IO.Path]::GetTempFileName(); try {" ^
  "Invoke-WebRequest -UseBasicParsing -TimeoutSec 180 'https://files.pythonhosted.org/packages/2c/c6/fa760e12a2483469e2bf5058c5faff664acf66cadb4df2ad6205b016a73d/imageio_ffmpeg-0.6.0-py3-none-win_amd64.whl' -OutFile $archive;" ^
  "if (([BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([IO.File]::ReadAllBytes($archive)))).Replace('-','') -ne '02fa47c83703c37df6bfe4896aab339013f62bf02c5ebf2dce6da56af04ffc0a') { throw 'SHA256 hatasi' };" ^
  "Add-Type -AssemblyName System.IO.Compression.FileSystem; $zip = [IO.Compression.ZipFile]::OpenRead($archive); try {" ^
  "$entry = $zip.GetEntry('imageio_ffmpeg/binaries/ffmpeg-win-x86_64-v7.1.exe');" ^
  "[IO.Compression.ZipFileExtensions]::ExtractToFile($entry, (Join-Path (Get-Location) 'ffmpeg.exe'), $false)" ^
  "} finally { $zip.Dispose() } } finally { Remove-Item -LiteralPath $archive -Force }"
if errorlevel 1 (
  echo Kurulum basarisiz. Uyumlu ffmpeg.exe dosyasini uygulama klasorune ekleyin.
  if not defined CI pause
  popd
  exit /b 1
)
echo FFmpeg hazir. videokucult.exe dosyasini acabilirsiniz.
popd
exit /b 0
