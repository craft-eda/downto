-- gn, declared in package outer, is an uninstantiated package, so its
-- items are not visible beyond gn (LRM 4.7) and work.outer.gn.size in
-- an entity names nothing. NVC and GHDL reject it.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 153..160 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 164..168 work -> work@library
-- CHECK-NEXT: 169..174 outer -> work.outer@package
-- CHECK-NEXT: 175..177 gn -> work.outer.gn@package
-- CHECK-NEXT: 178..182 size -> unresolved
-- CHECK-NEXT: work.outer package t.vhd
-- CHECK-NEXT: 50..57 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 80..87 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 91..92 n -> work.outer.gn.n@generic
-- CHECK-NEXT: t.vhd:178..182: error[DT0215]: size is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)
-- CHECK-NOT: error
-- FILE: t.vhd
package outer is
  package gn is
    generic (N : natural);
    constant size : natural := N * 2;
  end package;
end package;
entity e is
  generic (n : natural := work.outer.gn.size);
end entity;
