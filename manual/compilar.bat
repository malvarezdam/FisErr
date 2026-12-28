@echo off
rem FisErr (c) 2026 Martin Alvarez de Araya. Uso gratuito citando al autor (ver LICENSE).
rem Compila los manuales: manual.tex -> Manual_FisErr.pdf y manual_en.tex -> Manual_FisErr_EN.pdf.
rem Usa lualatex directamente (latexmk necesita Perl). Dos pasadas: el indice y las
rem referencias se resuelven en la segunda.
rem Con el argumento "sinpausa" no espera una tecla al terminar (lo usa crear_distribucion.bat).
cd /d "%~dp0"
for %%M in (manual manual_en) do (
    lualatex -interaction=nonstopmode -halt-on-error %%M.tex >nul
    if errorlevel 1 goto fallo
    lualatex -interaction=nonstopmode -halt-on-error %%M.tex >nul
    if errorlevel 1 goto fallo
)
copy /y manual.pdf "Manual_FisErr.pdf" >nul
copy /y manual_en.pdf "Manual_FisErr_EN.pdf" >nul
del /q *.aux *.log *.toc *.out 2>nul
echo Listo: manual\Manual_FisErr.pdf y manual\Manual_FisErr_EN.pdf
if /i not "%~1"=="sinpausa" pause
exit /b 0

:fallo
echo La compilacion fallo: revisa el archivo .log en la carpeta manual
if /i not "%~1"=="sinpausa" pause
exit /b 1
