# Set Working Directory
Split-Path $MyInvocation.MyCommand.Path | Push-Location
[Environment]::CurrentDirectory = $PWD

Remove-Item "$env:RELOADEDIIMODS/AstralAscentQoL/*" -Force -Recurse
dotnet publish "./AstralAscentQoL.csproj" -c Release -o "$env:RELOADEDIIMODS/AstralAscentQoL" /p:OutputPath="./bin/Release" /p:ReloadedILLink="true"

# Restore Working Directory
Pop-Location