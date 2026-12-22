@echo off
call "%ProgramFiles(x86)%\Microsoft Visual Studio\2019\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
cl /nologo /O2 /MT /Foportable\model.obj /Feportable\engines\model\Release\assimp.exe tools\model.cpp
