-- An expanded name whose prefix is a block label is allowed only inside the
-- block (LRM 8.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 100..103 bit -> std.standard.bit@type
-- CHECK-NEXT: 128..129 t -> work.e(a).t@signal
-- CHECK-NEXT: 133..136 blk -> work.e(a).blk@label
-- CHECK-NEXT: 137..138 s -> unresolved
-- CHECK-NEXT: e.vhd:137..138: error[DT0215]: label blk does not enclose this place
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
  t <= blk.s;
end architecture;
