-- 4.7 makes no exception for the package around gn: after gn, gn.size
-- names nothing, while inside gn it denotes the constant (LRM 8.3). NVC
-- 1.23.1 and GHDL 6.1.0 reject the use after gn.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.outer package t.vhd
-- CHECK-NEXT: 50..57 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 80..87 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 91..92 n -> work.outer.gn.n@generic
-- CHECK-NEXT: 119..126 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 130..132 gn -> work.outer.gn@package
-- CHECK-NEXT: 133..137 size -> work.outer.gn.size@constant
-- CHECK-NEXT: 173..180 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 184..186 gn -> work.outer.gn@package
-- CHECK-NEXT: 187..191 size -> unresolved
-- CHECK-NEXT: t.vhd:187..191: error[DT0215]: size is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)
-- CHECK-NOT: error
-- FILE: t.vhd
package outer is
  package gn is
    generic (N : natural);
    constant size : natural := N * 2;
    constant twice : natural := gn.size * 2;
  end package;
  constant x : natural := gn.size;
end package;
