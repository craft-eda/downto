-- A block label is implicitly declared at the beginning of the architecture
-- declarative part, so a signal of the same name is a homograph (LRM 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: e.vhd:56..57: error[DT0216]: b is already declared in this declarative region
-- CHECK-NEXT: e.vhd:73..74: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal b : bit;
begin
  b : block
  begin
  end block;
end architecture;
