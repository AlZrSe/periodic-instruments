@echo off
setlocal

cargo build --release
if errorlevel 1 exit /b 1

set "BUNDLE=target\release\Periodic Instruments.vst3\Contents\x86_64-win"
if not exist "%BUNDLE%" mkdir "%BUNDLE%"

copy /Y "target\release\periodic_instruments.dll" "%BUNDLE%\Periodic Instruments.vst3" >nul
copy /Y "target\release\periodic_instruments.dll" "%BUNDLE%\Periodic Instruments.dll" >nul

echo VST3 bundle ready: target\release\Periodic Instruments.vst3\
