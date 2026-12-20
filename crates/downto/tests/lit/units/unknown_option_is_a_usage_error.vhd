-- Unknown options are rejected with status 2.
-- RUN: not --status 2 downto units --frobnicate e.vhd 2>&1 | FileCheck %s
-- CHECK: downto: unknown option --frobnicate
-- FILE: e.vhd
entity e is
end;
