-- A misspelt STD package is diagnosed too.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:8..14: error[DT0202]: no design unit std.textoi
-- FILE: e.vhd
use std.textoi.all;
entity e is
end;
