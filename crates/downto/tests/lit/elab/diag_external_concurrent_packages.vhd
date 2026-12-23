-- A package or package instance declared in an architecture is a region of
-- the pathname of an external name (LRM 8.7): its constants are named
-- through it from the root, and from an inner block with a circumflex. A
-- relative pathname starts in the innermost concurrent region around it,
-- so without the circumflex the block declares no such package.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant direct : natural = 8
-- CHECK-NEXT:   constant a5 : natural = 8
-- CHECK-NEXT:   constant a6 : natural = 5
-- CHECK-NEXT:   external constant .top.li.k : natural -> :top:li:k
-- CHECK-NEXT:   external constant .top.lp.k2 : natural -> :top:lp:k2
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant a7 : natural = 8
-- CHECK-NEXT:     constant a8 : ?
-- CHECK-NEXT:     external constant ^.li.k : natural -> :top:li:k
-- CHECK-NEXT:     external constant li.k : natural -> ?
-- CHECK-NEXT: t.vhd:531..560: error[DT0459]: li at :top:b is no block, generate statement, instance or package; the pathname li.k names no region (LRM 8.7) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is generic (w : natural); constant k : natural := w * 2; signal ps : bit; end package;
entity top is end entity;
architecture rtl of top is
  package li is new work.gp generic map (w => 4);
  constant direct : natural := li.k;
  package lp is constant k2 : natural := 5; end package;
  constant a5 : natural := << constant .top.li.k : natural >>;
  constant a6 : natural := << constant .top.lp.k2 : natural >>;
begin
  b : block
    constant a7 : natural := << constant ^.li.k : natural >>;
    constant a8 : natural := << constant li.k : natural >>;
  begin end block;
end architecture;
