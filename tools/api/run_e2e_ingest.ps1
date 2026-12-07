# Chay that cac luong HTTP cua edp-api tren may chu that (GD1d5b: ingest; GD1d5a: xac thuc; GD1d5c: chu de, auto-edit, Recipe; GD1d5d: xuat file va lo). Chi ASCII.
# Dung (tu goc du an, sau `. E:\tools\edp-env.ps1`):
#   powershell -NoProfile -File tools\api\run_e2e_ingest.ps1 [-Jobs 1] [-Port 18082]
# Dung release edp-raw-cli va edp-auto (target\release), build debug edp-api, mo hinh o <goc>\models (hoac EDP_MODEL_DIR); can GPU NVIDIA.
# Ket qua o target\review\g1d5b\e2e\ (steps.txt, *-result.log UTF-8). Khong in ten tep RAW. Thoat 0 CHI KHI ca nam luong deu co tep ket qua va thoat 0.
param([int]$Jobs = 0, [int]$Port = 18082)
$ErrorActionPreference = "Continue"
$Root = (Resolve-Path "$PSScriptRoot\..\..").Path
$Target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root "target" }
$Out = Join-Path $Root "target\review\g1d5b\e2e"
$Py = Join-Path $Root "spikes\.venv\Scripts\python.exe"
$u8 = New-Object System.Text.UTF8Encoding($false)
function Log($m) { [IO.File]::AppendAllText("$Out\steps.txt", "$m`r`n", $u8) }
Remove-Item -Recurse -Force $Out -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $Out | Out-Null
Set-Location $Root
if (-not (Test-Path $Py)) { Log "python missing: $Py"; Log "DONE"; exit 3 }

# chay mot script Python; tra ve ma thoat, hoac 97 neu khong co tep ket qua (khong bao gio tin $LASTEXITCODE cu)
function Run-Py($script, $argList, $stdoutFile, $resultFile) {
    $global:LASTEXITCODE = 99
    & $Py -X utf8 $script @argList 2>&1 | Out-File -Encoding utf8 $stdoutFile
    $code = $LASTEXITCODE
    if (-not (Test-Path $resultFile) -or ((Get-Item $resultFile).Length -eq 0)) { return 97 }
    return $code
}

cargo build -j 1 -p edp-api --bin edp-api --example e2e_admin 2>&1 | Out-File -Encoding utf8 "$Out\build.log"
Log "build exit $LASTEXITCODE"
& $Py -X utf8 "$Root\tools\api\e2e_files.py" "$Out\files.txt" 2>&1 | ForEach-Object { Log $_ }
if (-not (Test-Path "$Out\files.txt")) { Log "files.txt missing"; Log "DONE"; exit 4 }

$Data = "$Out\data"
$env:EDP_DATA_DIR = $Data
$env:EDP_BIND = "127.0.0.1:$Port"
# GD1d23: bat MFA + JWT cho luong xac thuc v2 (khoa chi de kiem thu, KHONG dung khi van hanh).
$env:EDP_JWT_KEY = "ZWRwLWUyZS1qd3Qta2V5LTAxMjM0NTY3ODlhYmNkZWY="
$env:EDP_MFA_KEY = "ZWRwLWUyZS1tZmEta2V5LTAxMjM0NTY3ODlhYmNkZWY="
$env:EDP_PUBLIC_BASE_URL = "http://127.0.0.1:$Port"
$env:EDP_E2E_TOTP_FILE = "$Out\admin.totp"
if (-not $env:EDP_RAW_CLI) { $env:EDP_RAW_CLI = Join-Path $Root "target\release\edp-raw-cli.exe" }
if (-not $env:EDP_AUTO_CLI) { $env:EDP_AUTO_CLI = Join-Path $Root "target\release\edp-auto.exe" }
if (-not $env:EDP_MODEL_DIR) { $env:EDP_MODEL_DIR = Join-Path $Root "models" }
if ($Jobs -gt 0) { $env:EDP_MAX_DECODE_JOBS = "$Jobs" }
$env:EDP_E2E_ADMIN_PASSWORD = "mat-khau-manh-123"
& "$Target\debug\examples\e2e_admin.exe" admin@example.com 2>&1 | ForEach-Object { Log "e2e_admin: ok" }
$srv = Start-Process -FilePath "$Target\debug\edp-api.exe" -ArgumentList "serve" -RedirectStandardOutput "$Out\server.out" -RedirectStandardError "$Out\server.err" -PassThru -WindowStyle Hidden
Log "server pid $($srv.Id)"
$up = $false
1..40 | ForEach-Object { if (-not $up) { try { if ((Invoke-WebRequest "http://127.0.0.1:$Port/healthz" -UseBasicParsing -TimeoutSec 2).StatusCode -eq 200) { $up = $true } } catch { Start-Sleep 1 } } }
Log "server up: $up"
$rc = 1
if ($up) {
    $url = "http://127.0.0.1:$Port"
    $env:EDP_E2E_DB = "$Data\edp.sqlite"
    $env:EDP_E2E_DATA = $Data
    $env:EDP_E2E_LOG = "$Out\e2e-result.log"
    $c1 = Run-Py "$Root\tools\api\e2e_ingest.py" @($url, "admin@example.com", "$Out\files.txt") "$Out\e2e-stdout.log" "$Out\e2e-result.log"
    Log "ingest e2e exit $c1"
    # hoi quy d5a: luong xac thuc tren cung may chu (e2e_auth.py khong ghi EDP_E2E_LOG nen dung stdout lam tep ket qua)
    $c2 = Run-Py "$Root\tools\api\e2e_auth.py" @($url, "admin@example.com") "$Out\auth-stdout.log" "$Out\auth-stdout.log"
    Log "auth e2e exit $c2"
    # GD1d5c: chu de, auto-edit va Recipe co revision
    $env:EDP_E2E_LOG = "$Out\autoedit-result.log"
    $c3 = Run-Py "$Root\tools\api\e2e_autoedit.py" @($url, "admin@example.com", "$Out\files.txt") "$Out\autoedit-stdout.log" "$Out\autoedit-result.log"
    Log "autoedit e2e exit $c3"
    # GD1d5d: xuat file, tai ve, lo, ZIP (can GPU)
    $env:EDP_E2E_LOG = "$Out\export-result.log"
    $c4 = Run-Py "$Root\tools\api\e2e_export.py" @($url, "admin@example.com", "$Out\files.txt") "$Out\export-stdout.log" "$Out\export-result.log"
    Log "export e2e exit $c4"
    # GD1d23: xac thuc v2 (loi moi, MFA, ma khoi phuc, JWT, 429)
    $env:EDP_E2E_LOG = "$Out\authv2-result.log"
    $c5 = Run-Py "$Root\tools\api\e2e_auth_v2.py" @($url, "admin@example.com") "$Out\authv2-stdout.log" "$Out\authv2-result.log"
    Log "authv2 e2e exit $c5"
    if (($c1 -eq 0) -and ($c2 -eq 0) -and ($c3 -eq 0) -and ($c4 -eq 0) -and ($c5 -eq 0)) { $rc = 0 }
}
Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue
Start-Sleep 2
Log "server stopped: $(-not (Get-Process -Id $srv.Id -ErrorAction SilentlyContinue))"
Log "edp-raw-cli running: $((Get-Process edp-raw-cli -ErrorAction SilentlyContinue | Measure-Object).Count)"
Log "RC $rc"
Log "DONE"
exit $rc
