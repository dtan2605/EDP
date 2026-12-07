# Bo do che do AI (GD1d10d Task 5): dung edp-api that, tai mot RAW, chay web\tests-eval (cau hinh L, M, H) qua may chu that. Chi ASCII.
# Dung (tu goc du an, sau `. E:\tools\edp-env.ps1`):
#   powershell -NoProfile -File tools\web\run_ai_eval.ps1 -Port 18174 -File <duong dan tuyet doi bo do .json> [-Split dev] [-Configs L,M,H] [-Raw <RAW>]
# Can: cargo build duoc (dung -j 1), llama-server va model o E:\tools\llm, web\node_modules.
# Ket qua o target\review\d10d\ (eval_<bo>_<split>_<cau hinh>.json, run.log, build.log, vitest.log, server.out, server.err).
# Thoat 0 CHI KHI vitest thoat 0. Thoat 6 khi bo nho ao trong duoi 3 GB (BLOCKED).
param(
    [Parameter(Mandatory = $true)][int]$Port,
    [Parameter(Mandatory = $true)][string]$File,
    [string]$Split = "",
    [string]$Configs = "L,M,H",
    [string]$Raw = "spikes\samples\DSC_0995.NEF"
)
$ErrorActionPreference = "Continue"
$Root = (Resolve-Path "$PSScriptRoot\..\..").Path
$Target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root "target" }
$Out = Join-Path $Root "target\review\d10d"
$u8 = New-Object System.Text.UTF8Encoding($false)
function Log($m) { [IO.File]::AppendAllText("$Out\run.log", "$m`r`n", $u8) }
New-Item -ItemType Directory -Force $Out | Out-Null
Remove-Item "$Out\run.log", "$Out\server.out", "$Out\server.err" -ErrorAction SilentlyContinue
Set-Location $Root
$rc = 1
$srv = $null

try {
    # 0. bo nho ao
    $os = Get-CimInstance Win32_OperatingSystem
    $freeGB = [math]::Round($os.FreeVirtualMemory / 1MB, 1)
    Log "bo nho ao trong: $freeGB GB"
    if ($freeGB -lt 3) { Log "BLOCKED: bo nho ao duoi 3 GB"; $rc = 6; return }

    # 1. kiem tra tep va mo hinh
    if (-not (Test-Path $File)) { Log "thieu tep bo do: $File"; $rc = 3; return }
    $FileFull = (Resolve-Path $File).Path
    $llamaExe = "E:\tools\llm\llama\llama-server.exe"
    $llamaModel = "E:\tools\llm\Qwen3-4B-Q4_K_M.gguf"
    $RawFull = Join-Path $Root $Raw
    if (-not ((Test-Path $llamaExe) -and (Test-Path $llamaModel) -and (Test-Path $RawFull))) {
        Log "thieu llama-server, model hoac RAW: $llamaExe | $llamaModel | $RawFull"; $rc = 4; return
    }

    # 2. dung may chu
    cargo build -j 1 -p edp-api --bin edp-api --example e2e_admin 2>&1 | Out-File -Encoding utf8 "$Out\build.log"
    $b = $LASTEXITCODE
    Log "build exit $b"
    if ($b -ne 0) { $rc = 5; return }

    $env:EDP_E2E_ADMIN_PASSWORD = "mat-khau-manh-123"
    $Data = "$Out\data"
    Remove-Item -Recurse -Force $Data -ErrorAction SilentlyContinue
    $env:EDP_DATA_DIR = $Data
    $env:EDP_BIND = "127.0.0.1:$Port"
    $env:EDP_RAW_CLI = if ($env:EDP_RAW_CLI) { $env:EDP_RAW_CLI } else { Join-Path $Root "target\release\edp-raw-cli.exe" }
    $env:EDP_AUTO_CLI = if ($env:EDP_AUTO_CLI) { $env:EDP_AUTO_CLI } else { Join-Path $Root "target\release\edp-auto.exe" }
    $env:EDP_MODEL_DIR = if ($env:EDP_MODEL_DIR) { $env:EDP_MODEL_DIR } else { Join-Path $Root "models" }
    $env:EDP_MAX_DECODE_JOBS = "1"
    $env:EDP_LLAMA_SERVER = $llamaExe
    $env:EDP_LLM_MODEL = $llamaModel
    $env:EDP_AI_EDIT_PROMPT_VERSION = "3"
    & "$Target\debug\examples\e2e_admin.exe" admin@example.com 2>&1 | ForEach-Object { Log "e2e_admin: ok" }
    $srv = Start-Process -FilePath "$Target\debug\edp-api.exe" -ArgumentList "serve" -RedirectStandardOutput "$Out\server.out" -RedirectStandardError "$Out\server.err" -PassThru -WindowStyle Hidden
    Log "server pid $($srv.Id)"
    $up = $false
    for ($i = 0; $i -lt 40 -and -not $up; $i++) {
        try { if ((Invoke-WebRequest "http://127.0.0.1:$Port/healthz" -UseBasicParsing -TimeoutSec 2).StatusCode -eq 200) { $up = $true } } catch { Start-Sleep 1 }
    }
    Log "server up: $up"
    if (-not $up) { $rc = 7; return }

    # 3. chay bo do (vitest rieng, khong nam trong npm test)
    $env:EVAL_BASE_URL = "http://127.0.0.1:$Port"
    $env:EVAL_USER = "admin@example.com"
    $env:EVAL_PASSWORD = $env:EDP_E2E_ADMIN_PASSWORD
    $env:EVAL_RAW = $RawFull
    $env:EVAL_FILE = $FileFull
    $env:EVAL_SPLIT = $Split
    $env:EVAL_CONFIGS = $Configs
    $env:EVAL_OUT = $Out
    Push-Location "$Root\web"
    $global:LASTEXITCODE = 99
    & npx vitest run --config vitest.eval.config.ts 2>&1 | Out-File -Encoding utf8 "$Out\vitest.log"
    $vt = $LASTEXITCODE
    Pop-Location
    Log "vitest exit $vt"
    if ($vt -eq 0) { $rc = 0 } else { $rc = 1 }
}
finally {
    if ($srv) { Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue }
    Start-Sleep 2
    if ($srv) { Log "server stopped: $(-not (Get-Process -Id $srv.Id -ErrorAction SilentlyContinue))" }
    Log "llama-server con chay: $((Get-Process llama-server -ErrorAction SilentlyContinue | Measure-Object).Count)"
    Log "RC $rc"
    Log "DONE"
}
exit $rc
