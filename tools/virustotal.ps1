# VirusTotal scan of a release, used by .github/workflows/release.yml and virustotal.yml.
#
# 1. Uploads valtrix.exe and the release zip to VirusTotal (public API, key in $env:VT_API_KEY).
# 2. Waits for the exe's analysis (up to ~10 min) and reads its detection counts.
# 3. Replaces the "### VirusTotal" section of the release notes with links to both reports.
# 4. Updates the VirusTotal badge in README.md on the default branch and pushes it
#    (skipped for pre-releases), so the README always shows the latest release's result.
#
# Needs: gh (GH_TOKEN), git, curl.exe; the job must have `contents: write`.
param(
    [Parameter(Mandatory)] [string] $Tag,
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Zip,
    [string] $Repo = $env:GITHUB_REPOSITORY
)
$ErrorActionPreference = "Stop"
if (-not $env:VT_API_KEY) { throw "VT_API_KEY is not set" }
$api = "https://www.virustotal.com/api/v3"

function Send-File([string] $path) {
    $url = "$api/files"
    # Files over 32 MB need a one-off upload URL.
    if ((Get-Item $path).Length -gt 32MB) {
        $url = (curl.exe -s --fail --url "$api/files/upload_url" --header "x-apikey: $env:VT_API_KEY" | ConvertFrom-Json).data
    }
    $resp = curl.exe -s --fail --request POST --url $url --header "x-apikey: $env:VT_API_KEY" --form "file=@$path"
    if ($LASTEXITCODE -ne 0) { throw "VirusTotal upload failed for $path" }
    return ($resp | ConvertFrom-Json).data.id
}

function Get-Sha256([string] $path) { (Get-FileHash -Algorithm SHA256 $path).Hash.ToLowerInvariant() }

$exeHash = Get-Sha256 $Exe
$zipHash = Get-Sha256 $Zip
$analysis = Send-File $Exe
Send-File $Zip | Out-Null
Write-Host "Uploaded; exe analysis $analysis"

# Wait for the exe's analysis. The public API allows 4 requests a minute: poll every 30 s.
$stats = $null
for ($i = 0; $i -lt 20; $i++) {
    Start-Sleep -Seconds 30
    $a = curl.exe -s --url "$api/analyses/$analysis" --header "x-apikey: $env:VT_API_KEY" | ConvertFrom-Json
    if ($a.data.attributes.status -eq "completed") { $stats = $a.data.attributes.stats; break }
    Write-Host "Analysis $($a.data.attributes.status)…"
}

$exeLink = "https://www.virustotal.com/gui/file/$exeHash"
$zipLink = "https://www.virustotal.com/gui/file/$zipHash"
if ($stats) {
    $flagged = [int]$stats.malicious + [int]$stats.suspicious
    $total = $flagged + [int]$stats.undetected + [int]$stats.harmless
    $label = "$flagged%2F$total"
    $color = if ($flagged -eq 0) { "brightgreen" } elseif ($flagged -le 3) { "yellow" } else { "red" }
    $summary = "$flagged / $total engines flag ``valtrix.exe``"
} else {
    $label = "scanned"; $color = "blue"; $summary = "analysis still running, see the report"
}
Write-Host "Result: $summary"

# Release notes: one "### VirusTotal" section, replaced on a re-scan.
$body = gh release view $Tag --repo $Repo --json body --jq .body
$body = "$body"
if ($body -match "### VirusTotal") { $body = ($body -split "`n### VirusTotal")[0] }
$section = @(
    "", "### VirusTotal", "",
    "- ``valtrix.exe`` ($summary): $exeLink",
    "- ``$(Split-Path $Zip -Leaf)``: $zipLink"
) -join "`n"
$notes = Join-Path $env:RUNNER_TEMP "vt-notes.md"
[IO.File]::WriteAllText($notes, $body.TrimEnd() + "`n" + $section + "`n")
gh release edit $Tag --repo $Repo --notes-file $notes

# README badge on the default branch (stable releases only).
if ($Tag.Contains("-")) { Write-Host "Pre-release: README badge left alone"; return }
$branch = gh repo view $Repo --json defaultBranchRef --jq .defaultBranchRef.name
$work = Join-Path $env:RUNNER_TEMP "readme"
git clone --quiet --depth 1 --branch $branch "https://x-access-token:$($env:GH_TOKEN)@github.com/$Repo.git" $work
$readme = Join-Path $work "README.md"
$text = [IO.File]::ReadAllText($readme)
$badge = "[![VirusTotal](https://img.shields.io/badge/VirusTotal-$label-$color?logo=virustotal&logoColor=white)]($exeLink)"
$new = [regex]::Replace($text, '\[!\[VirusTotal\]\([^)]*\)\]\([^)]*\)', $badge.Replace('$', '$$'))
if ($new -eq $text) { Write-Host "README badge unchanged"; return }
[IO.File]::WriteAllText($readme, $new)
git -C $work config user.name "github-actions[bot]"
git -C $work config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git -C $work commit --quiet -am "docs: VirusTotal result for $Tag [skip ci]"
git -C $work push --quiet origin $branch
Write-Host "README badge updated"
