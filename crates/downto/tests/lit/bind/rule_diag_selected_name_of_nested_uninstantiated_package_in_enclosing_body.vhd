-- The body of outer is not the body of gn, so gn.size there is outside
-- gn (LRM 4.7). NVC 1.23.1 and GHDL 6.1.0 reject it.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.d2 entity t.vhd
-- CHECK-NEXT: work.d2(a) architecture t.vhd
-- CHECK-NEXT: 289..291 d2 -> work.d2@entity
-- CHECK-NEXT: work.outer package t.vhd
-- CHECK-NEXT: 50..57 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 80..87 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 91..92 n -> work.outer.gn.n@generic
-- CHECK-NEXT: 133..140 natural -> std.standard.natural@subtype
-- CHECK-NEXT: work.outer package body t.vhd
-- CHECK-NEXT: 197..204 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 221..223 gn -> work.outer.gn@package
-- CHECK-NEXT: 224..228 size -> unresolved
-- CHECK-NEXT: t.vhd:224..228: error[DT0215]: size is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)
-- CHECK-NOT: error
-- FILE: t.vhd
package outer is
  package gn is
    generic (N : natural);
    constant size : natural := N * 2;
  end package;
  function f return natural;
end package;
package body outer is
  function f return natural is begin return gn.size; end;
end package body;
entity d2 is end;
architecture a of d2 is
begin
end;
