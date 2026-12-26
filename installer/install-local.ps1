#Requires -Version 5.1
<#
.SYNOPSIS
    VT3S HUB 本地安装脚本（便携 exe -> 目标目录 + 桌面/开始菜单快捷方式 + install.json）
.EXAMPLE
    .\install-local.ps1
    .\install-local.ps1 -Force
    .\install-local.ps1 -Exe 'D:\build\vt3s-hub.exe' -Dest 'C:\VT3S HUB'
#>
[CmdletBinding()]
param(
    [string]$Exe = '..\target\release\vt3s-hub.exe',
    [string]$Dest = 'D:\VT3S HUB',
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$AppName = 'VT3S HUB'
$AppVersion = '1.0.24'

function Fail([string]$Message) {
    [Console]::Error.WriteLine("[$AppName] $Message")
    exit 1
}

try {
    # 1) 校验源 exe
    $exePath = if ([System.IO.Path]::IsPathRooted($Exe)) { $Exe } else { Join-Path $PSScriptRoot $Exe }
    $exePath = [System.IO.Path]::GetFullPath($exePath)
    if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
        Fail "找不到 exe：$exePath"
    }

    # 2) 检查运行中的 vt3s-hub（-Force 时结束进程）
    $running = @(Get-Process -Name 'vt3s-hub' -ErrorAction SilentlyContinue)
    if ($running.Count -gt 0) {
        Write-Host "[$AppName] 检测到 vt3s-hub 正在运行（PID: $($running.Id -join ', ')）。"
        if (-not $Force) {
            Fail 'exe 被占用。请先关闭 VT3S HUB，或加 -Force 强制结束进程后覆盖安装。'
        }
        $running | Stop-Process -Force -ErrorAction Stop
        Start-Sleep -Milliseconds 600
        $stillRunning = @(Get-Process -Name 'vt3s-hub' -ErrorAction SilentlyContinue)
        if ($stillRunning.Count -gt 0) {
            Fail '强制结束后 vt3s-hub 仍在运行，无法覆盖。'
        }
    }

    # 3) 建目录
    $destPath = [System.IO.Path]::GetFullPath($Dest)
    if (-not (Test-Path -LiteralPath $destPath -PathType Container)) {
        New-Item -ItemType Directory -Path $destPath -Force -ErrorAction Stop | Out-Null
    }
    $targetExe = Join-Path $destPath 'vt3s-hub.exe'

    # 4) 复制覆盖
    Copy-Item -LiteralPath $exePath -Destination $targetExe -Force -ErrorAction Stop

    # 5) 桌面与开始菜单快捷方式（WScript.Shell，重复运行直接覆盖）
    $shell = New-Object -ComObject WScript.Shell
    $desktopDir = $shell.SpecialFolders('Desktop')
    $startMenuDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
    $shortcutPaths = @(
        (Join-Path $desktopDir "$AppName.lnk"),
        (Join-Path $startMenuDir "$AppName.lnk")
    )
    foreach ($lnk in $shortcutPaths) {
        if (-not (Test-Path -LiteralPath (Split-Path -Parent $lnk) -PathType Container)) {
            New-Item -ItemType Directory -Path (Split-Path -Parent $lnk) -Force -ErrorAction Stop | Out-Null
        }
        $sc = $shell.CreateShortcut($lnk)
        $sc.TargetPath = $targetExe
        $sc.WorkingDirectory = $destPath
        $sc.IconLocation = "$targetExe,0"
        $sc.Description = $AppName
        $sc.Save()
    }

    # 6) 写 install.json
    $item = Get-Item -LiteralPath $targetExe -ErrorAction Stop
    $hash = (Get-FileHash -LiteralPath $targetExe -Algorithm SHA256 -ErrorAction Stop).Hash
    $record = [ordered]@{
        installed_at    = (Get-Date).ToString('o')
        version         = $AppVersion
        source_path     = $exePath
        target_path     = $targetExe
        exe_size_bytes  = $item.Length
        sha256          = $hash
    }
    $jsonPath = Join-Path $destPath 'install.json'
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($jsonPath, ($record | ConvertTo-Json -Depth 4) + "`r`n", $utf8NoBom)

    # 7) 输出大小与 sha256
    Write-Host ("[{0}] 已安装到：{1}" -f $AppName, $targetExe)
    Write-Host ("大小：{0} bytes" -f $item.Length)
    Write-Host ("SHA256：{0}" -f $hash)
}
catch {
    Fail ("安装失败：{0}" -f $_.Exception.Message)
}


