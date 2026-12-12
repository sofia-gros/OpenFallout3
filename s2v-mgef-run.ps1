$ErrorActionPreference = 'Continue'
Set-Location A:\Project\openfo3-s2-w04
$env:CARGO_TARGET_DIR = 'A:\tmp\s2t-w04'
$env:CARGO_BUILD_JOBS = '6'
$log = 'A:\Project\openfo3-re\staging\s2v-mgef-build.log'
"=== cargo check -p fo3_esm ===" | Out-File $log -Encoding ascii
& C:\Users\metal\.cargo\bin\cargo.exe check -p fo3_esm 2>&1 | Out-File $log -Append -Encoding ascii
"CHECK_EXIT=$LASTEXITCODE" | Out-File $log -Append -Encoding ascii
"=== cargo test -p fo3_esm ===" | Out-File $log -Append -Encoding ascii
& C:\Users\metal\.cargo\bin\cargo.exe test -p fo3_esm 2>&1 | Out-File $log -Append -Encoding ascii
"TEST_EXIT=$LASTEXITCODE" | Out-File $log -Append -Encoding ascii
"DONE" | Out-File $log -Append -Encoding ascii
