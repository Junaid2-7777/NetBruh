# Can Windows give the owner the same values back?

[Measured sizes](owner-results.json) · [Proposed storage](../local-vault.md) · [User workflow](../../plan/portal-builder.md)

**Yes for these in-memory samples.** On 31 December 2026, Windows DPAPI under the current logon returned exactly the same bytes for all six buffers. No site, credentials, saved file, existing encrypted data or other account participated. The test created its own synthetic input and handled only the output it had just produced.

| Synthetic payload | Before, bytes | After protection, bytes | Recovered |
| --- | ---: | ---: | --- |
| 1 multilingual row | 60 | 278 | Exact |
| 2 multilingual rows | 119 | 342 | Exact |
| 3 multilingual rows | 178 | 406 | Exact |
| 8 multilingual rows | 473 | 694 | Exact |
| 50 multilingual rows | 3,033 | 3,254 | Exact |
| 64 KiB ASCII buffer | 65,536 | 65,766 | Exact |

The small JSON rows carry Unicode, leading zeros and whitespace. Their number and size do not represent account populations. The final buffer tests the proposed input-size boundary, not a full valid portal record. The 50-row example already needs more than 2,560 bytes before protecting it. That makes a single [generic Credential Manager blob](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw) a poor general store. Even one layer of protection made the 64 KiB sample larger than 64 KiB. Set a separate bounded envelope size after testing the actual nested format and version header. Do not use today's exact expansion as an API contract.

PowerShell 7.6.9 with .NET 10.0.14 used [ProtectedData](https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.protecteddata?view=windowsdesktop-10.0), a Windows wrapper for [the protection API](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata), with [CurrentUser](https://learn.microsoft.com/en-us/dotnet/api/system.security.cryptography.dataprotectionscope?view=windowsdesktop-10.0). No machine-wide scope. The routine confirms recoverability in the same process and context. It says nothing about service profile loading after reboot, separation between users, replay protection, actual files, permissions, secure deletion, crashes or the browser's copies. Other programs running as the same owner may also be able to use that authority.

## Reproduce with invented data

Run the self-contained block in a new PowerShell 7 session on Windows. It accepts no files, names, keys or accounts. Keep the input fictional. It clears its own byte arrays as housekeeping. Managed strings and copies can outlive the test. This block is **not** the proposed production credential path.

~~~powershell
$ErrorActionPreference = 'Stop'
$utf8 = [System.Text.UTF8Encoding]::new($false,$true)
$scope = [System.Security.Cryptography.DataProtectionScope]::CurrentUser
$results = foreach ($size in @(1,2,3,8,50,65536)) {
    if ($size -lt 65536) {
        $sampleRows = @(for ($i=1; $i -le $size; $i++) {
            [ordered]@{row=$i; text="  00$i / 演示 / சோதனை / $([char]0x00e9)  "}
        })
        $payload = ConvertTo-Json -InputObject $sampleRows -Depth 4 -Compress
        $clear = $utf8.GetBytes($payload)
    } else {
        $clear = $utf8.GetBytes(('A' * $size))
    }
    $sealed = [System.Security.Cryptography.ProtectedData]::Protect($clear,$null,$scope)
    $returned = [System.Security.Cryptography.ProtectedData]::Unprotect($sealed,$null,$scope)
    try {
        if ($clear.Length -ne $returned.Length) { throw 'Length mismatch' }
        for ($i=0; $i -lt $clear.Length; $i++) {
            if ($clear[$i] -ne $returned[$i]) { throw 'Round trip mismatch' }
        }
        [ordered]@{
            sample = $(if ($size -lt 65536) { "synthetic_fields_$size" } else { "size_boundary" })
            clear_bytes = $clear.Length
            sealed_bytes = $sealed.Length
            equal_after_return = $true
        }
    } finally {
        foreach ($bytes in @($clear,$returned,$sealed)) {
            [System.Array]::Clear($bytes,0,$bytes.Length)
        }
    }
}
[ordered]@{
    method = 'Windows DPAPI via ProtectedData, CurrentUser, local synthetic buffers only'
    powershell = $PSVersionTable.PSVersion.ToString()
    dotnet = [System.Environment]::Version.ToString()
    observations = $results
} | ConvertTo-Json -Depth 5
~~~
