# Dung may chu thu de chu du an duyet bang mat (GD1d7c). Dat du bien moi truong, gom ca mo hinh tao chu de tu mo ta.
# Chay: .\tools\api\start_review_server.ps1 [-Port 18110] [-Name manual] [-AdminEmail ban@example.com]
# Lan dau (thu muc du lieu chua co) se hoi tao quan tri. Dung Ctrl+C de tat; xoa du lieu thu: Remove-Item -Recurse -Force target\review\<Name>
param(
  [int]$Port = 18110,
  [string]$Name = "manual",
  [string]$AdminEmail = "ban@example.com",
  # Cho phép chạy bản build ở thư mục đích khác (ví dụ target\d12) mà không
  # phải dừng máy chủ đang giữ target\debug\edp-api.exe. Đề xuất của trợ lý, 2026-12-06.
  [string]$Exe = ""
)
$ErrorActionPreference = "Stop"
. E:\tools\edp-env.ps1
$root = "E:\Project\EDP"
Set-Location $root

$env:EDP_DATA_DIR = "$root\target\review\$Name"
$env:EDP_BIND = "127.0.0.1:$Port"
$env:EDP_WEB_DIR = "$root\web\dist"
$env:EDP_RAW_CLI = "$root\target\release\edp-raw-cli.exe"
$env:EDP_AUTO_CLI = "$root\target\release\edp-auto.exe"
$env:EDP_MODEL_DIR = "$root\models"
$env:EDP_MAX_DECODE_JOBS = "1"

# CR-012: dùng đúng runtime SAM3 local; không dùng Python hệ thống.
$sam3Python = "E:\tools\sam3-venv\Scripts\python.exe"
$sam3Worker = "$root\tools\sam3\sam3_worker.py"
$sam3Model = "E:\tools\sam3-checkpoints\sam3.pt"
if ((Test-Path $sam3Python) -and (Test-Path $sam3Worker) -and (Test-Path $sam3Model)) {
  $env:EDP_SAM3_PYTHON = $sam3Python
  $env:EDP_SAM3_WORKER = $sam3Worker
  $env:EDP_SAM3_MODEL = $sam3Model
  # CR-012: bf16 de vua 4 GiB VRAM (dinh 2,15 GiB); fp32 het bo nho khi suy luan.
  $env:EDP_SAM3_DEVICE = "cuda"
  $env:EDP_SAM3_DTYPE = "bf16"
  Write-Host "SAM3: BAT (runtime E:\tools\sam3-venv, CUDA bf16, dinh 2,15 GiB VRAM)."
} else {
  Write-Warning "Khong du SAM3 runtime/checkpoint; object mask se khong chay."
}

# Xac thuc v2 (GD1d23): chi dung cho may chu thu tren may nay. KHONG dung khoa nay khi van hanh.
$env:EDP_JWT_KEY = "AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA="
$env:EDP_MFA_KEY = "ISIjJCUmJygpKissLS4vMDEyMzQ1Njc4OTo7PD0+P0A="
$env:EDP_PUBLIC_BASE_URL = "http://127.0.0.1:$Port"
Write-Host "Xac thuc v2: BAT (MFA bat buoc voi quan tri, JWT cho client ngoai). Khoa co dinh chi de thu."

$smtpUrl = $env:EDP_SMTP_URL
if ($smtpUrl) {
  Write-Host "SMTP: BAT (gui thu moi that)."
} else {
  Write-Warning "Chua dat EDP_SMTP_URL/EDP_SMTP_FROM: loi moi van tao duoc, giao dien hien lien ket de tu sao chep."
}

$llama = "E:\tools\llm\llama\llama-server.exe"
$model = "E:\tools\llm\Qwen3-4B-Q4_K_M.gguf"
if ((Test-Path $llama) -and (Test-Path $model)) {
  $env:EDP_LLAMA_SERVER = $llama
  $env:EDP_LLM_MODEL = $model
  Write-Host "Tao chu de moi tu mo ta: BAT (mo hinh o E:\tools\llm)."
} else {
  Write-Warning "Khong thay llama-server hoac mo hinh o E:\tools\llm: chi dung duoc chu de co san, tao chu de moi tu mo ta se bao chua cai mo hinh."
}

$vlm = "E:\tools\models\s16\Qwen3VL-4B-Instruct-Q4_K_M.gguf"
$mmproj = "E:\tools\models\s16\mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf"
if ((Test-Path $vlm) -and (Test-Path $mmproj)) {
  $env:EDP_VLM_MODEL = $vlm
  $env:EDP_VLM_MMPROJ = $mmproj
  Write-Host "AI hieu anh (mo ta canh) va lo: BAT (mo hinh thi giac o E:\tools\models\s16)."
} else {
  Write-Warning "Khong thay mo hinh thi giac o E:\tools\models\s16: AI chay khong co mo ta anh."
}

$exe = if ($Exe) { $Exe } else { "$root\target\debug\edp-api.exe" }
if (-not (Test-Path $exe)) { throw "Chua co $exe. Build: cargo build -j 1 -p edp-api --bin edp-api" }
if (-not (Test-Path $env:EDP_DATA_DIR)) {
  Write-Host "Lan dau: tao tai khoan quan tri $AdminEmail (go mat khau hai lan)."
  & $exe create-admin --email $AdminEmail
}
Write-Host "Mo http://127.0.0.1:$Port/ bang Chrome hoac Edge. Ctrl+C de tat."
& $exe serve
