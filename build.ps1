$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=s -C panic=abort -C strip=symbols scene.rs -o scene.wasm
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$module = [Convert]::ToBase64String([IO.File]::ReadAllBytes("$PSScriptRoot/scene.wasm"))
$html = [IO.File]::ReadAllText("$PSScriptRoot/card.html").Replace('__WASM__',$module)
[IO.Directory]::CreateDirectory("$PSScriptRoot/docs") | Out-Null
[IO.File]::WriteAllText("$PSScriptRoot/docs/index.html",$html)