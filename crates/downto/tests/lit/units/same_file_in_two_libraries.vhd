-- One file may be analysed into two libraries.
-- RUN: downto units a=e.vhd b=e.vhd | FileCheck %s
-- CHECK: a.e entity e.vhd
-- CHECK-NEXT: b.e entity e.vhd
-- FILE: e.vhd
entity e is
end;
