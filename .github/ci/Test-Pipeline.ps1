# Local contract tests. Never call GitHub or run the PE fixture.
. (Join-Path $PSScriptRoot 'Release.ps1')
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$work = Join-Path $root "target/ci-tests/$([guid]::NewGuid())"
$fixture = Join-Path $env:SystemRoot 'System32/where.exe'
$sha = 'a' * 40
function Expect-Failure([scriptblock]$Action, [string]$Message) {
    try { & $Action } catch {
        if ($_.Exception.Message.Contains($Message)) { return }
        throw
    }
    throw "Expected error containing $Message"
}
function Invoke-ReleaseApi {
    param($Method,$Resource,$Payload,$Upload)
    switch -Wildcard ("$Method $Resource") {
        'GET git/ref/tags/*' { return @{object=@{type='tag';sha='annotated'}} }
        'GET git/tags/annotated' { return @{object=@{type='commit';sha=$state.head}} }
        'GET releases?per_page=*' { if ($state.item) { return $state.item }; return }
        'POST releases/generate-notes' { return @{body='Test notes'} }
        'POST releases' {
            if ($state.item -or !$Payload.draft) { throw 'Duplicate or non-draft creation' }
            $state.item = [pscustomobject]($Payload + @{id=10;assets=@();html_url='offline fixture'})
            return $state.item
        }
        'POST releases/10/assets*' {
            if ($state.interrupt -and $state.item.assets.Count -eq 1) { throw 'Interrupted' }
            $file = Get-Item $Upload
            $asset = [pscustomobject]@{
                name=$file.Name;size=$file.Length;state='uploaded'
                digest='sha256:' + (Get-FileHash $Upload).Hash.ToLowerInvariant()
            }
            $state.item.assets += $asset
            return $asset
        }
        'GET releases/10' { return $state.item }
        'PATCH releases/10' {
            if ($state.item.assets.Count -ne 4 -or $Payload.draft -or
                ($state.item.prerelease -ne ($Payload.make_latest -eq 'false'))) { throw 'Unsafe publish' }
            $state.item.draft = $false
            return $state.item
        }
        default { throw "Unexpected request $Method $Resource" }
    }
}
try {
    foreach ($invalid in '','1.2.3','V1.2.3','v01.0.0','v1.0','v1.0.0-beta','v1.2.3-rc.01','v1.2.3/other','v1.0.0+build') {
        Expect-Failure { Assert-VersionTag $invalid } 'Expected vX'
    }
    Assert-VersionTag 'v0.0.1-alpha.1'
    foreach ($version in '0.2.0', '0.2.0-rc.1', '0.2.0-alpha.0', '0.2.0-beta.2') {
        foreach ($inputVersion in $version, "v$version") {
            $canonical = ConvertTo-ReleaseTag $inputVersion
            if ($canonical -cne "v$version") { throw "Wrong tag for $inputVersion" }
            if ((Get-ArchiveName $canonical) -cne "CS2-Network-v$version-windows-x64.zip") { throw 'Wrong archive name' }
        }
    }
    foreach ($invalid in '', 'V0.2.0', 'vv0.2.0', '0.02.0', '0.2', '0.2.0-rc.01', "0.2.0`nOTHER=value") {
        Expect-Failure { ConvertTo-ReleaseTag $invalid } 'Expected vX'
    }
    Assert-VersionTag 'v0.0.1-beta.0'
    Expect-Failure { Assert-WindowsBinary "$root/Cargo.toml" } 'Missing MZ'
    foreach ($tag in '', 'v1.0.0', 'v1.1.0-rc.2') {
        $out = "$work/build$tag"
        $assets = "$out/assets"
        $archive = Get-ArchiveName $tag
        New-Distribution $root $out $fixture $tag $sha '0.1.0' 'fixture' 'offline'
        Assert-Distribution $root $assets $tag $sha
        Expect-Failure { Assert-Distribution $root $assets $tag ('b'*40) } 'Wrong build identity'
        if ($tag) {
            $state = @{head='moved';item=$null;interrupt=$true}
            $publish = { Publish-Distribution $root $assets $tag $sha }
            Expect-Failure $publish 'moved or does not'
            $state.head = $sha
            Expect-Failure $publish 'Interrupted'
            $original = $state.item.body
            $state.item.body = 'foreign draft'
            Expect-Failure $publish 'different draft'
            $state.item.body = $original
            $first = $state.item.assets[0]
            $digest = $first.digest
            $first.digest = 'corrupt'
            Expect-Failure $publish 'Remote file verification failed'
            $first.digest = $digest
            $state.interrupt = $false
            $null = & $publish
            Expect-Failure $publish 'Refusing to edit'
        }
        Clear-Content "$assets/$Manifest"
        Expect-Failure { Assert-Distribution $root $assets $tag $sha } 'Invalid outer checksum'
        $zip = [IO.Compression.ZipFile]::Open("$assets/$archive",'Update')
        try { $null = $zip.CreateEntry('extra') } finally { $zip.Dispose() }
        Get-Checksums $assets @($archive,$Binary,$InfoFile) | Set-Content "$assets/$Manifest" -Encoding ascii
        Expect-Failure { Assert-Distribution $root $assets $tag $sha } 'Unexpected or missing'
        Write-Output "Verified offline contract for $archive"
    }
} finally {
    if (Test-Path -LiteralPath $work) {
        $resolved = (Resolve-Path -LiteralPath $work).Path
        $expected = [IO.Path]::GetFullPath($work)
        if ($resolved -cne $expected -or (Split-Path $resolved -Parent) -ne (Join-Path $root 'target\ci-tests')) {
            throw 'Unexpected test workspace'
        }
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
