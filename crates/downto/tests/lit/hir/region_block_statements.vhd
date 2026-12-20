-- Block statements: header interfaces and declarations form the block's region;
-- its guard and maps are expressions of the concurrent body.
-- RUN: downto hir --bodies e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label b block
-- CHECK-NEXT: 1 signal x : (subtype bit)
-- CHECK-NEXT: block b
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant g in : (subtype integer)
-- CHECK-NEXT: 1 ports
-- CHECK-NEXT: 0 signal p in : (subtype bit)
-- CHECK-NEXT: 2 signal guard : boolean implicit
-- CHECK-NEXT: 3 signal inner : (subtype bit)
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: b: block guard (= x '1') generic map ((=> g 3)) port map ((=> p x))
-- CHECK-NEXT: signal-assign inner guarded <= [p]
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal x : bit;
begin
  b : block (x = '1') is
    generic (g : integer);
    generic map (g => 3);
    port (p : in bit);
    port map (p => x);
    signal inner : bit;
  begin
    inner <= guarded p;
  end block b;
end architecture;
