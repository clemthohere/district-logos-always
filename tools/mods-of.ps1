# Read-only: list a process's modules whose name matches a pattern (path, base, size).
param([int]$Id, [string]$Like = 'larp-image*')
(Get-Process -Id $Id).Modules | Where-Object { $_.ModuleName -like $Like } |
  ForEach-Object { '{0}  base {1:x}  size {2:x}' -f $_.FileName, [int64]$_.BaseAddress, $_.ModuleMemorySize }
