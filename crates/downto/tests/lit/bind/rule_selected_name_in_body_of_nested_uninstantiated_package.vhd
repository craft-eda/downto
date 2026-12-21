-- Within the body of gn, nested in the body of outer, gn.size and
-- work.outer.gn.size denote the constant of gn (LRM 4.7, 8.3), also in
-- the body of a subprogram there. GHDL 6.1.0 accepts it; NVC 1.23.1
-- rejects expanded names inside the uninstantiated package.
-- RUN: downto bind t.vhd | FileCheck %s
-- CHECK: work.outer package t.vhd
-- CHECK-NEXT: 50..57 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 80..87 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 91..92 n -> work.outer.gn.n@generic
-- CHECK-NEXT: 120..127 natural -> std.standard.natural@subtype
-- CHECK-NEXT: work.outer package body t.vhd
-- CHECK-NEXT: 217..224 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 228..230 gn -> work.outer.gn@package
-- CHECK-NEXT: 231..235 size -> work.outer.gn.size@constant
-- CHECK-NEXT: 263..270 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 297..301 work -> work@library
-- CHECK-NEXT: 302..307 outer -> work.outer@package
-- CHECK-NEXT: 308..310 gn -> work.outer.gn@package
-- CHECK-NEXT: 311..315 size -> work.outer.gn.size@constant
-- CHECK-NEXT: 318..320 gn -> work.outer.gn@package
-- CHECK-NEXT: 321..325 size -> work.outer.gn.size@constant
-- CHECK-NEXT: 328..329 k -> work.outer(body).gn.k@constant
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package outer is
  package gn is
    generic (N : natural);
    constant size : natural := N * 2;
    function f return natural;
  end package;
end package;
package body outer is
  package body gn is
    constant k : natural := gn.size + 1;
    function f return natural is
    begin
      return work.outer.gn.size + gn.size + k;
    end function;
  end package body;
end package body;
