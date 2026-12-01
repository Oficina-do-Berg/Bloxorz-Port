@echo off
chcp 65001 >nul
title Bloxorz PC Port - Gerador de Executavel
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File "%~dp0bloxorz-pc\recomp.ps1" "%~1"
