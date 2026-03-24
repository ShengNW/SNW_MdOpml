@echo off
set "SNW_ROOT=D:\exe\SNW_"
set "RUSTUP_HOME=%SNW_ROOT%\rustup"
set "CARGO_HOME=%SNW_ROOT%\cargo"
set "CARGO_TARGET_DIR=D:/exe/SNW_/target"
set "GNU_SELF=%RUSTUP_HOME%\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
set "PATH=%GNU_SELF%;%CARGO_HOME%\bin;%PATH%"
