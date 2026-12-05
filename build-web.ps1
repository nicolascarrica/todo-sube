# Builds the browser version into dist/web and zips it, ready to upload to itch.io.
# Needs the target once: rustup target add wasm32-unknown-unknown
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

cargo build --release --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force dist/web | Out-Null
Copy-Item web/index.html, web/mq_js_bundle.js dist/web/
Copy-Item target/wasm32-unknown-unknown/release/todo-sube.wasm dist/web/
Compress-Archive -Path dist/web/* -DestinationPath dist/todo-sube-web.zip -Force

Write-Host "Done: dist/todo-sube-web.zip"
