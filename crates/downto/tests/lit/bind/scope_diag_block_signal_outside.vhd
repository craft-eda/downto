-- Block declarations are local to the block (LRM 12.2) and not visible after it.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 100..103 bit -> std.standard.bit@type
-- CHECK-NEXT: 128..129 t -> work.e(a).t@signal
-- CHECK-NEXT: 133..134 s -> unresolved
-- CHECK-NEXT: e.vhd:133..134: error[DT0206]: s is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal t : bit;
begin
  blk : block
    signal s : bit;
  begin
  end block;
  t <= s;
end architecture;
