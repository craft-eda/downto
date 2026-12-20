-- Expanded names may use an enclosing block label, the architecture name or the
-- entity name as prefix (LRM 8.3) to reach hidden or local declarations.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..30 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 63..64 e -> work.e@entity
-- CHECK-NEXT: 81..84 bit -> std.standard.bit@type
-- CHECK-NEXT: 121..124 bit -> std.standard.bit@type
-- CHECK-NEXT: 138..139 s -> work.e(a).blk.s@signal
-- CHECK-NEXT: 143..144 a -> work.e(a)@architecture
-- CHECK-NEXT: 145..146 s -> work.e(a).s@signal
-- CHECK-NEXT: 152..155 blk -> work.e(a).blk@label
-- CHECK-NEXT: 156..157 s -> work.e(a).blk.s@signal
-- CHECK-NEXT: 161..162 e -> work.e@entity
-- CHECK-NEXT: 163..164 p -> work.e.p@port
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  port (p : in bit);
end entity;
architecture a of e is
  signal s : bit;
begin
  blk : block
    signal s : bit;
  begin
    s <= a.s;
    blk.s <= e.p;
  end block;
end architecture;
