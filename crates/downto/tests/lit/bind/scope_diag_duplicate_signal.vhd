-- Two homographs in the same declarative region are illegal (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 78..81 bit -> std.standard.bit@type
-- CHECK-NEXT: e.vhd:74..75: error[DT0208]: s is already declared in this declarative region
-- CHECK-NEXT: e.vhd:56..57: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
  signal s : bit;
begin
end architecture;
