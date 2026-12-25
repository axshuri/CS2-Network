# This boundary is replaced by a local API double in Test-Pipeline.ps1.
. (Join-Path $PSScriptRoot 'Distribution.ps1')

function Invoke-ReleaseApi {
    param([string]$Method, [string]$Resource, [hashtable]$Payload, [string]$Upload)
    if (!$env:GH_TOKEN) { throw 'Missing scoped GitHub token' }
    $server = if ($Upload) { 'https://uploads.github.com' } else { 'https://api.github.com' }
    $options = @{
        Uri = "$server/repos/$env:GITHUB_REPOSITORY/$Resource"
        Method = $Method
        Headers = @{
            Authorization = "Bearer $env:GH_TOKEN"
            Accept = 'application/vnd.github+json'
            'X-GitHub-Api-Version' = '2022-11-28'
        }
        TimeoutSec = 180
        MaximumRedirection = 0
        ErrorAction = 'Stop'
    }
    if ($Upload) {
        $options.InFile = $Upload
        $options.ContentType = 'application/octet-stream'
    } elseif ($Payload) {
        $options.Body = [Text.Encoding]::UTF8.GetBytes(($Payload | ConvertTo-Json -Depth 6))
        $options.ContentType = 'application/json'
    }
    $result = Invoke-RestMethod @options
    return $result
}

function Assert-TagCommit([string]$Tag, [string]$Commit) {
    $reference = Invoke-ReleaseApi GET "git/ref/tags/$Tag"
    $object = $reference.object
    for ($i=0; $object.type -eq 'tag' -and $i -lt 8; $i++) {
        $object = (Invoke-ReleaseApi GET "git/tags/$($object.sha)").object
    }
    if ($object.type -ne 'commit' -or $object.sha -cne $Commit) { throw "Tag $Tag moved or does not point to the tested commit" }
}

function Find-TagRelease([string]$Tag) {
    # Listing with the write-scoped token includes drafts, unlike anonymous tag lookup.
    for ($page=1; ; $page++) {
        $items = @(Invoke-ReleaseApi GET "releases?per_page=100&page=$page")
        foreach ($item in $items) {
            if ($item.tag_name -ceq $Tag) { return $item }
        }
        if ($items.Count -lt 100) { return }
    }
}

function Assert-UploadedFile($Asset, [string]$File) {
    $local = Get-Item -LiteralPath $File
    $digest = 'sha256:' + (Get-FileHash -LiteralPath $File).Hash.ToLowerInvariant()
    if ($Asset.name -cne $local.Name -or $Asset.state -ne 'uploaded' -or
        $Asset.size -ne $local.Length -or $Asset.digest -cne $digest) {
        throw "Remote file verification failed for $($local.Name)"
    }
}

function Publish-Distribution {
    param([string]$Root, [string]$Assets, [string]$Tag, [string]$Commit)
    Assert-VersionTag $Tag
    Assert-Distribution $Root $Assets $Tag $Commit
    Assert-TagCommit $Tag $Commit
    $files = @(Get-ChildItem -LiteralPath $Assets -File | Sort-Object Name)
    $pre = $Tag.Contains('-')
    $manifestHash = (Get-FileHash -LiteralPath (Join-Path $Assets $Manifest)).Hash
    $marker = "<!-- cs2-network $Commit $manifestHash -->"
    $release = Find-TagRelease $Tag
    if ($null -ne $release) {
        if (!$release.draft) { throw "Release $Tag is published. Refusing to edit it." }
        if (!$release.body.Contains($marker) -or $release.prerelease -ne $pre) {
            throw 'A different draft already exists. Review it before retrying.'
        }
    } else {
        $notes = Invoke-ReleaseApi POST 'releases/generate-notes' @{ tag_name=$Tag; target_commitish=$Commit }
        $summary = $notes.body
        $url = "https://github.com/$env:GITHUB_REPOSITORY"
        if ([string]::IsNullOrWhiteSpace($summary)) {
            $summary = "- [Source and commit history for $Tag]($url/commits/$Commit)"
        }
        $channel = if ($pre) { 'Prerelease' } else { 'Stable' }
        $body = @(
            "## CS2 Network Intelligence $Tag"
            "$channel | Windows x64 | MSVC | Portable ZIP and standalone executable"
            ''
            "## Changes"
            $summary
            ''
            '## Build verification'
            "[Actions run]($url/actions/runs/$env:GITHUB_RUN_ID) passed formatting, Clippy, tests, Cargo check, release compilation and headless startup."
            "Commit: $Commit. Compare downloaded files with SHA256SUMS.txt. BUILD-INFO.json records the toolchain and package version."
            ''
            '## Known limitations'
            'Headless startup does not validate native graphics or live networking. UDP probes cannot reconstruct a full path. Firewall rules affect all programs at the selected UDP endpoint.'
            "[Limitations]($url/blob/$Commit/KNOWN_LIMITATIONS.md) | [User guide]($url/blob/$Commit/USER_GUIDE.md)"
            $marker
        ) -join "`n"
        $release = Invoke-ReleaseApi POST 'releases' @{
            tag_name=$Tag; target_commitish=$Commit; name="CS2 Network Intelligence $Tag"
            draft=$true; prerelease=$pre; body=$body
        }
    }
    if (!$release.draft -or $release.tag_name -cne $Tag) { throw 'Expected a matching draft' }
    $id = $release.id
    foreach ($asset in $release.assets) {
        if ($files.Name -cnotcontains $asset.name) { throw 'Unexpected draft asset' }
        Assert-UploadedFile $asset (Join-Path $Assets $asset.name)
    }
    foreach ($file in $files) {
        if (@($release.assets | Where-Object name -CEQ $file.Name).Count -gt 0) { continue }
        $escaped = [uri]::EscapeDataString($file.Name)
        $uploaded = Invoke-ReleaseApi POST "releases/$id/assets?name=$escaped" -Upload $file.FullName
        Assert-UploadedFile $uploaded $file.FullName
    }
    $check = Invoke-ReleaseApi GET "releases/$id"
    if (!$check.draft -or $check.tag_name -cne $Tag -or $check.prerelease -ne $pre -or !$check.body.Contains($marker)) {
        throw 'Draft changed during upload'
    }
    Assert-ExactNames @($check.assets | ForEach-Object name) $files.Name
    foreach ($asset in $check.assets) { Assert-UploadedFile $asset (Join-Path $Assets $asset.name) }
    Assert-TagCommit $Tag $Commit
    $latest = if ($pre) { 'false' } else { 'legacy' }
    $published = Invoke-ReleaseApi PATCH "releases/$id" @{ draft=$false; make_latest=$latest }
    if ($published.draft -or $published.tag_name -cne $Tag -or $published.prerelease -ne $pre) { throw 'Unexpected publish response' }
    Write-Output "Published $($published.html_url)"
}
