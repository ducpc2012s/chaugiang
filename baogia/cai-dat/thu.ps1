# Thử như người dùng thật trên Windows: cài bản cũ, làm việc trong cửa sổ, đóng,
# tự cập nhật lên bản mới, rồi gỡ. Chỉ chạy trên máy dựng: có cài và gỡ phần mềm.
param([string]$Old, [string]$New, [string]$Version)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Chỉ chạy trên GitHub Actions' }
Set-Location (Join-Path $PSScriptRoot '..')
$anh = (New-Item -ItemType Directory -Force 'anh-thu').FullName
$exe = "$env:LOCALAPPDATA\Programs\BaoGiaChauGiang\baogia.exe"
$data = "$env:LOCALAPPDATA\BaoGiaChauGiang"
$at = 'http://127.0.0.1:8686'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

function Need($ok, $what) { if ($ok) { Write-Output "ĐẠT  $what" } else { throw "HỎNG $what" } }
function Until($what, [scriptblock]$f, $sec = 60) {
  for ($i = 0; $i -lt $sec * 2; $i++) { try { if (& $f) { return } } catch {}; Start-Sleep -Milliseconds 500 }
  throw "HỎNG quá ${sec}s: $what"
}
function Shot($name) {
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $m = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  $g = [System.Drawing.Graphics]::FromImage($m); $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $m.Save("$anh\$name.png"); $g.Dispose(); $m.Dispose()
}
function Procs { @(Get-Process baogia -ErrorAction SilentlyContinue) }
function Ver { (Invoke-WebRequest "$at/phien-ban" -TimeoutSec 2).Content }
function Uninst { @('HKCU:\Software', 'HKLM:\Software', 'HKLM:\Software\WOW6432Node' | ForEach-Object { Get-ItemProperty "$_\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue } | Where-Object { $_.DisplayName -like '*Châu Giang*' -or $_.URLInfoAbout -like '*chaugiang*' }) }
function Close-App { (Procs) | Where-Object MainWindowHandle -ne 0 | ForEach-Object { $_.CloseMainWindow() | Out-Null }; Until 'phần mềm đóng' { (Procs).Count -eq 0 } 20 }
function Drive($step) { node "$env:RUNNER_TEMP\thu\thu.mjs" $step $anh $Version; if ($LASTEXITCODE) { throw "HỎNG bước $step" } }
function Msi($msiArgs, $log) { $p = Start-Process msiexec -ArgumentList ($msiArgs + " /l*v `"$anh\$log.log`"") -Wait -PassThru; $p.ExitCode }

$web = $null
try {
  New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\thu" | Out-Null
  Copy-Item cai-dat/thu.mjs "$env:RUNNER_TEMP\thu\"
  Push-Location "$env:RUNNER_TEMP\thu"; npm init -y | Out-Null; npm install --no-audit --no-fund playwright-core@1 | Out-Null; Pop-Location

  Need ((Msi "/i `"$((Resolve-Path "$Old\BaoGiaChauGiang.msi").Path)`" /qn" 'cai') -eq 0) 'cài bộ cài im lặng'
  Need (Test-Path $exe) 'phần mềm nằm trong hồ sơ người dùng'
  Need ((Procs).Count -eq 0) 'cài im lặng không tự mở'
  $u = Uninst; Need ($u.Count -eq 1 -and $u[0].DisplayName -ceq 'Báo giá Châu Giang' -and $u[0].DisplayVersion -eq '0.0.1') "có trong danh sách ứng dụng: $($u.DisplayName) $($u.DisplayVersion), $($u.PSPath -replace '.*::')"
  foreach ($d in 'Desktop', 'Programs') { Need (Test-Path (Join-Path ([Environment]::GetFolderPath($d)) 'Báo giá Châu Giang.lnk')) "lối tắt ở $d" }
  Need ((Get-Item $exe).VersionInfo.ProductName -ceq 'Báo giá Châu Giang') 'thông tin tệp chạy tiếng Việt'

  $web = Start-Process python -ArgumentList "-m http.server 8799 --bind 127.0.0.1 --directory `"$((Resolve-Path $New).Path)`"" -PassThru -WindowStyle Hidden
  $env:BAOGIA_NGUON_CAP_NHAT = 'http://127.0.0.1:8799'
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9222'
  $t = Get-Date; Start-Process $exe
  Until 'máy chủ trả lời' { (Ver) -eq 'baogia 0.0.1' }
  Until 'có cửa sổ' { (Procs).MainWindowHandle -ne 0 }
  Write-Output "Mở trong $([int]((Get-Date) - $t).TotalMilliseconds) ms"
  Need ((Procs).Count -eq 1) 'một tiến trình, không có cửa sổ dòng lệnh'
  Need (Test-Path "$data\du-lieu\baogia.db") 'dữ liệu nằm riêng khỏi nơi cài'
  Drive 'lam-viec'
  Shot '1-cua-so'
  Start-Process $exe -Wait
  Need ((Procs).Count -eq 1) 'mở lần hai chỉ gọi cửa sổ đang có'
  Drive 'go-do'
  Close-App
  Need $true 'đóng cửa sổ là tắt hẳn'

  Start-Process $exe; Until 'mở lại' { (Ver) -eq 'baogia 0.0.1' }
  Drive 'cap-nhat'
  Shot '2-dang-cap-nhat'
  Until 'tự mở lại bằng bản mới' { (Ver) -eq "baogia $Version" } 120
  Until 'cửa sổ bản mới' { (Procs).MainWindowHandle -ne 0 }
  Start-Sleep 4; Shot '3-sau-cap-nhat'
  $u = Uninst; Need ($u.Count -eq 1 -and $u[0].DisplayVersion -eq $Version) "chỉ còn một bản, số $($u.DisplayVersion)"
  Need ((Invoke-WebRequest "$at/").Content -like '*Khách Thử Cửa Sổ*') 'dữ liệu còn nguyên sau cập nhật'
  Need (Test-Path "$data\du-lieu\sao-luu\truoc-cap-nhat-tu-0.0.1.db") 'có bản sao lưu trước cập nhật'

  # Bật dùng chung mạng nội bộ: lần mở thứ hai vẫn phải nhận ra bản đang chạy.
  Invoke-WebRequest "$at/cai-dat/mang" -Method Post -Body @{ lan = '1'; password = 'matkhau-thu' } | Out-Null
  Close-App; Start-Process $exe; Until 'mở lại khi bật mạng nội bộ' { (Ver) -eq "baogia $Version" }; Start-Sleep 2
  Start-Process $exe -Wait; Need ((Procs).Count -eq 1) 'bật mạng nội bộ vẫn chỉ một bản chạy'

  Need ((Msi "/i `"$((Resolve-Path "$Old\BaoGiaChauGiang.msi").Path)`" /qn" 'ha-cap') -ne 0) 'không cho cài đè bản cũ'
  Close-App
  Need ((Msi "/x `"$((Resolve-Path "$New\BaoGiaChauGiang.msi").Path)`" /qn" 'go') -eq 0) 'gỡ cài đặt'
  Need (-not (Test-Path $exe) -and (Uninst).Count -eq 0) 'gỡ sạch phần mềm'
  Need (-not (Test-Path (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Báo giá Châu Giang.lnk'))) 'gỡ sạch lối tắt'
  Need (Test-Path "$data\du-lieu\baogia.db") 'gỡ xong vẫn giữ dữ liệu'
} catch {
  Shot 'loi'; Get-Content "$data\du-lieu\nhat-ky.txt" -ErrorAction SilentlyContinue
  Get-ChildItem "$data\du-lieu\cap-nhat\*.log" -ErrorAction SilentlyContinue | Copy-Item -Destination $anh
  throw
} finally {
  if ($web) { Stop-Process $web -ErrorAction SilentlyContinue }
}
