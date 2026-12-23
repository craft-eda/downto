-- A buffer without problems is published with no diagnostics.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
-- FILE: a.vhd
entity e is end;
architecture a of e is signal s : integer := 1 + 2; begin end;
