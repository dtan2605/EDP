# Chay that giao dien web (GD1d6a): dung web, dung edp-api, mo may chu that phuc vu web/dist, chay Playwright tren Chrome va Edge. Chi ASCII.
# Dung (tu goc du an, sau `. E:\tools\edp-env.ps1`):
#   powershell -NoProfile -File tools\web\run_e2e_web.ps1 [-Jobs 1] [-Port 18090] [-Project chrome|edge] [-RawCount 3..10] [-Grep <mau ten test>]
# Can: release edp-raw-cli va edp-auto (target\release), mo hinh o <goc>\models (hoac EDP_MODEL_DIR), Chrome va Edge da cai, npm da cai (web\node_modules).
# Ket qua o target\review\g1d6a\e2e\ (steps.txt, build.log, web-build.log, playwright.log, server.out/err). Khong in ten tep RAW. Thoat 0 CHI KHI Playwright thoat 0.
param([int]$Jobs = 1, [int]$Port = 18090, [string]$Project = "", [int]$RawCount = 3, [string]$Grep = "")
$ErrorActionPreference = "Continue"
$Root = (Resolve-Path "$PSScriptRoot\..\..").Path
$Target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root "target" }
$Out = Join-Path $Root "target\review\g1d6a\e2e"
$Py = Join-Path $Root "spikes\.venv\Scripts\python.exe"
$u8 = New-Object System.Text.UTF8Encoding($false)
function Log($m) { [IO.File]::AppendAllText("$Out\steps.txt", "$m`r`n", $u8) }
Remove-Item -Recurse -Force $Out -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $Out | Out-Null
Set-Location $Root
if (-not (Test-Path $Py)) { Log "python missing: $Py"; Log "DONE"; exit 3 }

# 1. dung web
Push-Location "$Root\web"
npm run build 2>&1 | Out-File -Encoding utf8 "$Out\web-build.log"
$wb = $LASTEXITCODE
Pop-Location
Log "web build exit $wb"
if ($wb -ne 0 -or -not (Test-Path "$Root\web\dist\index.html")) { Log "DONE"; exit 5 }

# 2. dung may chu
cargo build -j 1 -p edp-api --bin edp-api --example e2e_admin 2>&1 | Out-File -Encoding utf8 "$Out\build.log"
Log "build exit $LASTEXITCODE"
& $Py -X utf8 "$Root\tools\api\e2e_files.py" "$Out\files.txt" 2>&1 | ForEach-Object { Log $_ }
if (-not (Test-Path "$Out\files.txt")) { Log "files.txt missing"; Log "DONE"; exit 4 }
# 3 tep RAW dau tien (JSON) cho Playwright
$three = [string[]]@(Get-Content -Encoding UTF8 "$Out\files.txt" | Select-Object -First $RawCount)
$env:EDP_E2E_FILES = ConvertTo-Json -Compress -InputObject $three

$Data = "$Out\data"
$env:EDP_DATA_DIR = $Data
$env:EDP_BIND = "127.0.0.1:$Port"
# GD1d23: bat MFA + JWT cho luong xac thuc v2 (khoa chi de kiem thu, KHONG dung khi van hanh).
$env:EDP_JWT_KEY = "ZWRwLWUyZS1qd3Qta2V5LTAxMjM0NTY3ODlhYmNkZWY="
$env:EDP_MFA_KEY = "ZWRwLWUyZS1tZmEta2V5LTAxMjM0NTY3ODlhYmNkZWY="
$env:EDP_PUBLIC_BASE_URL = "http://127.0.0.1:$Port"
$env:EDP_E2E_TOTP_FILE = "$Out\admin.totp"
# Bộ e2e web đăng nhập nhiều lần (mỗi trình duyệt 3 bài × nhiều bước MFA); trần thật 20/phút
# được kiểm riêng ở `tools/api/e2e_auth_v2.py` (pha B), nên ở đây nới trần auth.
$env:EDP_RATE_AUTH_PER_MINUTE = "300"
$env:EDP_WEB_DIR = "$Root\web\dist"
if (-not $env:EDP_RAW_CLI) { $env:EDP_RAW_CLI = Join-Path $Root "target\release\edp-raw-cli.exe" }
if (-not $env:EDP_AUTO_CLI) { $env:EDP_AUTO_CLI = Join-Path $Root "target\release\edp-auto.exe" }
if (-not $env:EDP_MODEL_DIR) { $env:EDP_MODEL_DIR = Join-Path $Root "models" }
if ($Jobs -gt 0) { $env:EDP_MAX_DECODE_JOBS = "$Jobs" }
# GĐ1d7b: mô hình ngôn ngữ cục bộ cho bài d7b (chỉ đặt khi cả hai tệp có mặt)
$llamaExe = "E:\tools\llm\llama\llama-server.exe"
$llamaModel = "E:\tools\llm\Qwen3-4B-Q4_K_M.gguf"
if ((Test-Path $llamaExe) -and (Test-Path $llamaModel)) {
    $env:EDP_LLAMA_SERVER = $llamaExe
    $env:EDP_LLM_MODEL = $llamaModel
    Log "llm: dat EDP_LLAMA_SERVER va EDP_LLM_MODEL"
    # GD1d18: mo hinh thi giac (mo ta anh) cho ai-plan va lo; thieu thi bo qua (scene null)
    $vlm = "E:\tools\models\s16\Qwen3VL-4B-Instruct-Q4_K_M.gguf"
    $mmproj = "E:\tools\models\s16\mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf"
    if ((Test-Path $vlm) -and (Test-Path $mmproj)) { $env:EDP_VLM_MODEL = $vlm; $env:EDP_VLM_MMPROJ = $mmproj; Log "vlm: dat EDP_VLM_MODEL va EDP_VLM_MMPROJ" }
} else {
    Write-Warning "Thieu llama-server hoac model: khong dat EDP_LLAMA_SERVER/EDP_LLM_MODEL (bai d7b se loi)"
    Log "CANH BAO llm: thieu llama-server hoac model"
}
$env:EDP_E2E_ADMIN_PASSWORD = "mat-khau-manh-123"
& "$Target\debug\examples\e2e_admin.exe" admin@example.com 2>&1 | ForEach-Object { Log "e2e_admin: ok" }
$srv = Start-Process -FilePath "$Target\debug\edp-api.exe" -ArgumentList "serve" -RedirectStandardOutput "$Out\server.out" -RedirectStandardError "$Out\server.err" -PassThru -WindowStyle Hidden
Log "server pid $($srv.Id)"
$up = $false
1..40 | ForEach-Object { if (-not $up) { try { if ((Invoke-WebRequest "http://127.0.0.1:$Port/healthz" -UseBasicParsing -TimeoutSec 2).StatusCode -eq 200) { $up = $true } } catch { Start-Sleep 1 } } }
Log "server up: $up"
$rc = 1
if ($up) {
    $env:BASE_URL = "http://127.0.0.1:$Port"
    $env:ADMIN_EMAIL = "admin@example.com"
    $env:ADMIN_PASSWORD = $env:EDP_E2E_ADMIN_PASSWORD
    Push-Location "$Root\web"
    $args2 = @("playwright", "test")
    if ($Project) { $args2 += @("--project", $Project) }
    if ($Grep) { $args2 += @("--grep", $Grep) }
    $global:LASTEXITCODE = 99
    & npx @args2 2>&1 | Out-File -Encoding utf8 "$Out\playwright.log"
    $pw = $LASTEXITCODE
    if (Test-Path "$Root\web\test-results\report.json") { Copy-Item "$Root\web\test-results\report.json" "$Out\report.json" }
    Pop-Location
    Log "playwright exit $pw"
    if ($pw -eq 0) { $rc = 0 }
}
Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue
Start-Sleep 2
Log "server stopped: $(-not (Get-Process -Id $srv.Id -ErrorAction SilentlyContinue))"
Log "edp-raw-cli running: $((Get-Process edp-raw-cli -ErrorAction SilentlyContinue | Measure-Object).Count)"
Log "RC $rc"
Log "DONE"
exit $rc
