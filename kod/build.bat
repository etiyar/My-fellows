@echo off
setlocal
cd /d "%~dp0"
echo Derleniyor... (build.log dosyasina yazilir)
cargo build --release -p kedi-win > build.log 2>&1
if errorlevel 1 (
  echo HATA: build.log dosyasina bakin.
  type build.log
  pause
  exit /b 1
)
if not exist dagitim mkdir dagitim
copy /y target\release\kedi-win.exe dagitim\KediMasaustu.exe >nul
xcopy /e /i /y /q ..\kediler dagitim\kediler >nul
echo Tamam. dagitim\KediMasaustu.exe calistirabilirsiniz. >> build.log
echo Tamam: dagitim\KediMasaustu.exe
pause
