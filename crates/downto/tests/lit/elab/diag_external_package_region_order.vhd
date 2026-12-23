-- The names written in a package declared in an architecture are relative
-- to the package (LRM 8.7): a simple name denotes an object of the package,
-- a circumflex the architecture. The objects of the package are elaborated
-- in order (LRM 14.2, 14.4.1), so a name of one declared later in it is
-- reported, and the constants declared after the package read its values.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant c0 : natural = 3
-- CHECK-NEXT:   constant a6 : natural = 6
-- CHECK-NEXT:   constant a7 : natural = 3
-- CHECK-NEXT:   external constant k2 : natural -> :top:lp:k2
-- CHECK-NEXT:   external constant ^.c0 : natural -> :top:c0
-- CHECK-NEXT:   external constant k6 : natural -> :top:lp:k6
-- CHECK-NEXT:   external constant .top.lp.k3 : natural -> :top:lp:k3
-- CHECK-NEXT:   external constant .top.lp.k4 : natural -> :top:lp:k4
-- CHECK-NEXT: t.vhd:282..309: error[DT0465]: k6 at :top:lp:k6 is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is end entity;
architecture rtl of top is
  constant c0 : natural := 3;
  package lp is
    constant k2 : natural := 5;
    constant k3 : natural := << constant k2 : natural >> + 1;
    constant k4 : natural := << constant ^.c0 : natural >>;
    constant k5 : natural := << constant k6 : natural >>;
    constant k6 : natural := 1;
  end package;
  constant a6 : natural := << constant .top.lp.k3 : natural >>;
  constant a7 : natural := << constant .top.lp.k4 : natural >>;
begin
end architecture;
