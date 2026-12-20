-- A unit without its final semicolon is not indexed.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: work.ok entity
-- CHECK-NOT: work.broken
-- CHECK: error[DT0101]
-- FILE: e.vhd
entity ok is
end;
entity broken is
