-- gn is declared in entity d3; its architecture is outside gn, so
-- gn.size names nothing there (LRM 4.7). NVC 1.23.1 and GHDL 6.1.0
-- reject it.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.d3 entity t.vhd
-- CHECK-NEXT: 46..53 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 76..83 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 87..88 n -> work.d3.gn.n@generic
-- CHECK-NEXT: work.d3(a) architecture t.vhd
-- CHECK-NEXT: 132..134 d3 -> work.d3@entity
-- CHECK-NEXT: 153..160 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 164..166 gn -> work.d3.gn@package
-- CHECK-NEXT: 167..171 size -> unresolved
-- CHECK-NEXT: t.vhd:167..171: error[DT0215]: size is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)
-- CHECK-NOT: error
-- FILE: t.vhd
entity d3 is
  package gn is
    generic (N : natural);
    constant size : natural := N * 2;
  end package;
end;
architecture a of d3 is
  constant x : natural := gn.size;
begin
end;
