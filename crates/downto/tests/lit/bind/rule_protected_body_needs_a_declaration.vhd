-- A protected type body completes a protected type declaration of the same
-- name in its declarative region, or for a body in a package body, in the
-- package (LRM 5.6.3). A body without one, including one whose name
-- denotes a type of another kind, is reported at its name.
-- NVC 1.23.1 and GHDL 6.1.0 both reject each of the three bodies.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:51..53: error[DT0206]: no protected type pt is declared for this protected type body
-- CHECK-NEXT: p.vhd:128..130: error[DT0206]: no protected type st is declared for this protected type body
-- CHECK-NEXT: p.vhd:243..245: error[DT0206]: no protected type qt is declared for this protected type body
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
end package;
package body p is
  type pt is protected body
  end protected body;
  type st is range 0 to 1;
  type st is protected body
  end protected body;
end package body;
entity e is
end entity;
architecture a of e is
  type qt is protected body
  end protected body;
begin
end architecture;
