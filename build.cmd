@echo off
call "%~dp0env.cmd"
cargo build --release
