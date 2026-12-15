<#
.SYNOPSIS
Wordbank 双端开发同步脚本（Windows PowerShell）

.EXAMPLE
.\scripts\sync.ps1
.\scripts\sync.ps1 pull -Test
.\scripts\sync.ps1 push "feat: 完善拼写特训"
.\scripts\sync.ps1 push -Message "wip" -SkipTest
.\scripts\sync.ps1 status
#>

[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet("sync", "pull", "push", "status")]
    [string]$Action = "sync",

    [Parameter(Position = 1)]
    [string]$Message = "",

    [switch]$SkipTest,
    [switch]$Test,
    [string]$Remote = "origin"
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

function Invoke-Git {
    param([string[]]$ArgsList)
    & git @ArgsList
    if ($LASTEXITCODE -ne 0) {
        throw "git $($ArgsList -join ' ') 执行失败（退出码 $LASTEXITCODE）"
    }
}

function Run-Tests {
    if ($SkipTest) {
        Write-Host "已跳过 cargo test（-SkipTest）" -ForegroundColor Yellow
        return
    }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "未找到 cargo，请先安装 Rust 工具链或添加 -SkipTest"
    }
    Write-Host "==> 运行 cargo test..." -ForegroundColor Cyan
    & cargo test
    if ($LASTEXITCODE -ne 0) {
        throw "cargo test 未通过，已中止推送。请修复测试后再同步。"
    }
}

$Branch = (& git symbolic-ref --short HEAD 2>$null)
if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($Branch)) {
    $Branch = (& git rev-parse --abbrev-ref HEAD)
    if ($LASTEXITCODE -ne 0) {
        throw "当前目录不是 Git 仓库：$Root"
    }
}
$Branch = $Branch.Trim()

function Has-RemoteBranch {
    & git rev-parse --verify "$Remote/$Branch" *> $null
    return ($LASTEXITCODE -eq 0)
}

function Do-Status {
    Write-Host "==> 获取远端状态 ($Remote/$Branch)..." -ForegroundColor Cyan
    Invoke-Git @("fetch", $Remote, "--prune")
    Write-Host "当前分支: $Branch"
    if (Has-RemoteBranch) {
        $counts = (& git rev-list --left-right --count "$Remote/$Branch...HEAD").Trim() -split "\s+"
        Write-Host "与 $Remote/$Branch 差异: 领先 $($counts[1]) 个提交 / 落后 $($counts[0]) 个提交"
    } else {
        Write-Host "远端尚无分支 $Remote/$Branch"
    }
    Write-Host ""
    & git status -sb
}

function Do-Pull {
    Write-Host "==> 拉取 $Remote/$Branch（rebase + autostash）..." -ForegroundColor Cyan
    Invoke-Git @("fetch", $Remote, "--prune")
    if (Has-RemoteBranch) {
        Invoke-Git @("pull", "--rebase", "--autostash", $Remote, $Branch)
    } else {
        Write-Host "远端尚无 $Remote/$Branch，跳过 pull。" -ForegroundColor Yellow
    }
    if ($Test) {
        Run-Tests
    }
    Write-Host "同步拉取完成。最近 5 条提交：" -ForegroundColor Green
    & git log -n 5 --oneline
}

function Do-Push {
    $dirty = (& git status --porcelain)
    if ($dirty) {
        Run-Tests
        Write-Host "==> 暂存并提交本地改动..." -ForegroundColor Cyan
        Invoke-Git @("add", "-A")
        $commitMsg = if ([string]::IsNullOrWhiteSpace($Message)) {
            "sync(windows): $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
        } else {
            $Message
        }
        Invoke-Git @("commit", "-m", $commitMsg)
    } else {
        Write-Host "工作区无未提交改动。" -ForegroundColor Yellow
    }

    Write-Host "==> 同步远端最新提交 ($Remote/$Branch)..." -ForegroundColor Cyan
    Invoke-Git @("fetch", $Remote, "--prune")
    if (Has-RemoteBranch) {
        Invoke-Git @("pull", "--rebase", $Remote, $Branch)
    }

    Write-Host "==> 推送到 $Remote/$Branch..." -ForegroundColor Cyan
    Invoke-Git @("push", "-u", $Remote, $Branch)
    Write-Host "推送完成。" -ForegroundColor Green
}

switch ($Action) {
    "status" { Do-Status }
    "pull"   { Do-Pull }
    "push"   { Do-Push }
    "sync" {
        $dirty = (& git status --porcelain)
        if ($dirty) {
            Do-Push
        } else {
            Do-Pull
            if (Has-RemoteBranch) {
                $ahead = [int]((& git rev-list --count "$Remote/$Branch..HEAD").Trim())
                if ($ahead -gt 0) {
                    Write-Host "==> 检测到本地领先 $ahead 个提交，正在推送..." -ForegroundColor Cyan
                    Invoke-Git @("push", "-u", $Remote, $Branch)
                }
            } else {
                Invoke-Git @("push", "-u", $Remote, $Branch)
            }
        }
    }
}
