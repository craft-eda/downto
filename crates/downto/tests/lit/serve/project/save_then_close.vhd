-- Saving a buffer of a project file makes its text the file's text on
-- disk, so closing it after the save keeps the edit. The repaired file is
-- published again at close, without a version, and has no diagnostics.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: publish a.vhd
-- CHECK-NEXT: 1:48-1:48 error DT0101 expected an expression
-- CHECK-NEXT: publish a.vhd v2 none
-- CHECK-NEXT: publish a.vhd none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
edit a.vhd 1:49 1:49 "1"
save a.vhd
close a.vhd
-- FILE: a.vhd
entity e is end;
architecture a of e is signal s : integer := 1 + ; begin end;
