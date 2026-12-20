-- Instantiated entities and configurations must exist.
-- RUN: not downto units top.vhd 2>&1 | FileCheck %s
-- CHECK: top.vhd:71..78: error[DT0202]: no design unit work.nowhere
-- CHECK-NEXT: top.vhd:106..111: error[DT0202]: no design unit work.nocfg
-- FILE: top.vhd
entity top is
end;
architecture rtl of top is
begin
  u1 : entity work.nowhere;
  u2 : configuration work.nocfg;
end;
