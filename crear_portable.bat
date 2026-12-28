@echo off
rem FisErr (c) 2026 Martin Alvarez de Araya. Uso gratuito citando al autor (ver LICENSE).
rem FisErr portable con su manual.
rem   portable\FisErr\  y  dist\FisErr-portable.zip
rem El .exe se compila con la biblioteca de C estatica (+crt-static): funciona en
rem cualquier Windows sin instalar Visual C++ Redistributable.
rem Usa manual\Manual_FisErr.pdf (se regenera con manual\compilar.bat).
setlocal
cd /d "%~dp0"

echo [1/2] Compilando FisErr portable...
set "RUSTFLAGS=-C target-feature=+crt-static"
cargo build --release -p fiserr --target-dir target\portable
if errorlevel 1 goto fallo
set "RUSTFLAGS="

echo [2/2] Armando la carpeta...
set "OUT=portable\FisErr"
if exist "%OUT%" rmdir /s /q "%OUT%"
mkdir "%OUT%\FisErr"
copy /y target\portable\release\fiserr.exe "%OUT%\FisErr\FisErr.exe" >nul
copy /y manual\Manual_FisErr.pdf          "%OUT%\FisErr\Manual FisErr.pdf" >nul
copy /y manual\Manual_FisErr_EN.pdf       "%OUT%\FisErr\FisErr Manual (English).pdf" >nul
copy /y LEEME_portable.txt         "%OUT%\LEEME.txt" >nul
copy /y LICENSE                            "%OUT%\LICENSE" >nul

if not exist dist mkdir dist
del /q dist\FisErr-portable.zip 2>nul
"%SystemRoot%\System32\tar.exe" -a -c -f dist\FisErr-portable.zip -C "%OUT%" FisErr LEEME.txt LICENSE
if errorlevel 1 goto fallo
echo   dist\FisErr-portable.zip
if /i not "%~1"=="sinpausa" pause
exit /b 0

:fallo
echo No se pudo crear FisErr portable.
if /i not "%~1"=="sinpausa" pause
exit /b 1
