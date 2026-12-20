-- An expanded name whose prefix is an entity or a statement label is
-- allowed only within that construct (LRM 8.3); a sibling architecture and
-- the statement part after a block are outside.
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 147..148 e -> work.e@entity
-- CHECK-NEXT: 165..168 bit -> std.standard.bit@type
-- CHECK-NEXT: 206..209 bit -> std.standard.bit@type
-- CHECK-NEXT: 234..235 s -> work.e(a).s@signal
-- CHECK-NEXT: 239..240 b -> work.e(a).b@label
-- CHECK-NEXT: 241..242 t -> unresolved
-- CHECK-NEXT: 246..247 s -> work.e(a).s@signal
-- CHECK-NEXT: 251..255 work -> work@library
-- CHECK-NEXT: 256..259 sub -> work.sub@entity
-- CHECK-NEXT: 260..261 p -> unresolved
-- CHECK-NEXT: e.vhd:241..242: error[DT0215]: label b does not enclose this place
-- CHECK-NEXT: e.vhd:260..261: error[DT0215]: entity work.sub does not enclose this place
-- CHECK-NOT: error
-- FILE: e.vhd
entity sub is
  port (p : in bit := '0');
end entity;
architecture rtl of sub is
begin
end architecture;
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  b : block is
    signal t : bit;
  begin
  end block;
  s <= b.t;
  s <= work.sub.p;
end architecture;
