# Builds the installers and puts everything a release needs in
# target/release/github. Nothing is uploaded.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

# Rust writes source paths into the program, and those hold the name of the
# account that built it.
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$paths = [ordered]@{ $env:USERPROFILE = 'user'; $cargo = 'cargo'; (rustc --print sysroot) = 'rust'; $PWD.Path = 'viro' }
$env:CARGO_ENCODED_RUSTFLAGS = ($paths.Keys | ForEach-Object { "--remap-path-prefix=$_=$($paths[$_])" }) -join [char]0x1f

npm run tauri build
if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }

$out = 'target/release/github'
if (Test-Path $out) { Remove-Item $out -Recurse }
New-Item $out -ItemType Directory | Out-Null
$version = (Select-String '^version = "(.+)"' Cargo.toml).Matches[0].Groups[1].Value
Copy-Item target/release/viro.exe, "target/release/bundle/nsis/VIRO_${version}_x64-setup.exe", "target/release/bundle/msi/VIRO_${version}_x64_en-US.msi" $out
Compress-Archive target/release/viro.exe, src-tauri/resources/PresentMon.exe, src-tauri/resources/PresentMon-LICENSE.txt, LICENSE, THIRD-PARTY.txt, PRIVACY.md, TERMS.md "$out/VIRO-standalone-x64.zip"

$text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes("$PWD/target/release/viro.exe"))
if ($text.Contains("Users\$env:USERNAME")) { throw 'The program contains the path of your account.' }

$sums = Get-ChildItem $out -File | Sort-Object Name | ForEach-Object {
    "$((Get-FileHash $_.FullName).Hash.ToLower())  $($_.Name)`n"
}
[IO.File]::WriteAllText("$PWD/$out/SHA256SUMS.txt", -join $sums)
Copy-Item docs/release-notes.md $out
Get-ChildItem $out | Format-Table Name, Length
